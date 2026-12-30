//! ADR-026 / V-009: optional GPU material path (CPU image stays the default).
//! Explicit capability: `GNOSIX_MATERIAL_GPU=1`; any failure falls back to CPU.

use super::{MaterialLook, ShellField, clamp01};
use bytemuck::{Pod, Zeroable};
use std::sync::OnceLock;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuParams {
    size: [f32; 4],
    light: [f32; 4],
    edge_ink: [f32; 4],
    tint: [f32; 4],
    dot: [f32; 4],
    wp: [[f32; 4]; 6],
    photo: [f32; 4],
}

struct GpuContext {
    device: wgpu::Device,
    queue: wgpu::Queue,
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::ComputePipeline,
}

static CONTEXT: OnceLock<Option<GpuContext>> = OnceLock::new();

/// Whether a GPU adapter/device was obtained in this process.
#[cfg(test)]
pub(super) fn available() -> bool {
    context().is_some()
}

/// Pure reading of the explicit capability value (opt-in, never default).
pub(crate) fn enabled_value(value: Option<&str>) -> bool {
    matches!(value, Some("1" | "true" | "on"))
}

/// Explicit capability: opt-in through the environment, never on by default.
pub(crate) fn enabled() -> bool {
    enabled_value(std::env::var("GNOSIX_MATERIAL_GPU").ok().as_deref())
}

fn context() -> Option<&'static GpuContext> {
    CONTEXT
        .get_or_init(|| {
            pollster::block_on(async {
                let instance =
                    wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
                let adapter = instance
                    .request_adapter(&wgpu::RequestAdapterOptions {
                        power_preference: wgpu::PowerPreference::HighPerformance,
                        compatible_surface: None,
                        force_fallback_adapter: false,
                        ..Default::default()
                    })
                    .await
                    .ok()?;
                let (device, queue) = adapter
                    .request_device(&wgpu::DeviceDescriptor::default())
                    .await
                    .ok()?;
                let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("gnosix-material-gpu"),
                    source: wgpu::ShaderSource::Wgsl(include_str!("material_gpu.wgsl").into()),
                });
                let storage = |binding: u32, read_only: bool| wgpu::BindGroupLayoutEntry {
                    binding,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                };
                let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("gnosix-material-gpu-layout"),
                    entries: &[
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::COMPUTE,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        storage(1, true),
                        storage(2, true),
                        storage(3, false),
                    ],
                });
                let pipeline_layout =
                    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                        label: Some("gnosix-material-gpu-pipeline-layout"),
                        bind_group_layouts: &[Some(&layout)],
                        immediate_size: 0,
                    });
                let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some("gnosix-material-gpu-pipeline"),
                    layout: Some(&pipeline_layout),
                    module: &shader,
                    entry_point: Some("main"),
                    compilation_options: Default::default(),
                    cache: None,
                });
                Some(GpuContext {
                    device,
                    queue,
                    layout,
                    pipeline,
                })
            })
        })
        .as_ref()
}

/// Render the material law on the GPU; `None` falls back to the CPU image.
pub(crate) fn render(
    field: &ShellField,
    look: &MaterialLook,
    photo: Option<&image::RgbaImage>,
) -> Option<image::RgbaImage> {
    let ctx = context()?;
    let (w, h) = (field.output.0.max(1.0), field.output.1.max(1.0));
    let (iw, ih) = (w.round() as u32, h.round() as u32);
    let count = (iw as usize) * (ih as usize);
    // Geometry: exact f = -distance and the same outward normal as the CPU.
    let mut geom = Vec::with_capacity(count);
    for iy in 0..ih {
        for ix in 0..iw {
            let qx = ix as f32 + 0.5;
            let qy = iy as f32 + 0.5;
            let f = -field.distance(qx, qy);
            let mut nx = 0.0_f32;
            let mut ny = 0.0_f32;
            if f < 18.0 && (look.light > 0.0 || look.glass > 0.0) {
                let gx = (field.distance(qx + 1.0, qy) - field.distance(qx - 1.0, qy)) * 0.5;
                let gy = (field.distance(qx, qy + 1.0) - field.distance(qx, qy - 1.0)) * 0.5;
                let g = (gx * gx + gy * gy).sqrt();
                if g > 1e-9 {
                    nx = gx / g;
                    ny = gy / g;
                }
            }
            geom.push([f, nx, ny, 0.0]);
        }
    }
    let (photo_buf, pw, ph, has) = match photo {
        Some(pic) => {
            let (pw, ph) = pic.dimensions();
            let mut v = Vec::with_capacity((pw as usize) * (ph as usize));
            for p in pic.pixels() {
                v.push([
                    f32::from(p[0]) / 255.0,
                    f32::from(p[1]) / 255.0,
                    f32::from(p[2]) / 255.0,
                    1.0,
                ]);
            }
            (v, pw as f32, ph as f32, 1.0_f32)
        }
        None => (vec![[0.0; 4]], 0.0, 0.0, 0.0),
    };
    let wp = look.wp.map(|c| [c[0], c[1], c[2], 0.0]);
    let params = GpuParams {
        size: [w, h, look.opacity, look.blur],
        light: [
            look.light,
            look.light_angle.to_radians(),
            look.grain,
            look.glass,
        ],
        edge_ink: [look.edge, look.ink[0], look.ink[1], look.ink[2]],
        tint: [look.tint[0], look.tint[1], look.tint[2], 0.0],
        dot: look.dot,
        wp,
        photo: [pw, ph, has, 0.0],
    };
    let device = &ctx.device;
    let make = |bytes: &[u8], usage: wgpu::BufferUsages| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: bytes.len().max(4) as u64,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    };
    let param_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: std::mem::size_of::<GpuParams>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    ctx.queue
        .write_buffer(&param_buf, 0, bytemuck::bytes_of(&params));
    let geom_buf = make(bytemuck::cast_slice(&geom), wgpu::BufferUsages::STORAGE);
    ctx.queue
        .write_buffer(&geom_buf, 0, bytemuck::cast_slice(&geom));
    let photo_gpu = make(
        bytemuck::cast_slice(&photo_buf),
        wgpu::BufferUsages::STORAGE,
    );
    ctx.queue
        .write_buffer(&photo_gpu, 0, bytemuck::cast_slice(&photo_buf));
    let out_bytes = (count * 16) as u64;
    let out_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: out_bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &ctx.layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: param_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: geom_buf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: photo_gpu.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: out_buf.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&ctx.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.dispatch_workgroups(iw.div_ceil(8), ih.div_ceil(8), 1);
    }
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: out_bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    encoder.copy_buffer_to_buffer(&out_buf, 0, &staging, 0, out_bytes);
    ctx.queue.submit(Some(encoder.finish()));
    let slice = staging.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    let _ = device.poll(wgpu::PollType::Wait {
        submission_index: None,
        timeout: None,
    });
    rx.recv().ok()?.ok()?;
    let mapped = slice.get_mapped_range().ok()?;
    let px: &[[f32; 4]] = bytemuck::cast_slice(&mapped);
    let mut bytes = Vec::with_capacity(count * 4);
    let q = |v: f32| (clamp01(v) * 255.0).round() as u8;
    for p in px {
        let a = clamp01(p[3]);
        let straight = |c: f32| {
            if a > 0.0 { clamp01(c / a) } else { 0.0 }
        };
        bytes.extend_from_slice(&[
            q(straight(p[2])),
            q(straight(p[1])),
            q(straight(p[0])),
            q(a),
        ]);
    }
    drop(mapped);
    staging.unmap();
    image::RgbaImage::from_raw(iw, ih, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_material_is_explicit_opt_in_never_the_default() {
        assert!(!enabled_value(None));
        assert!(!enabled_value(Some("0")));
        assert!(!enabled_value(Some("false")));
        assert!(!enabled_value(Some("")));
        assert!(enabled_value(Some("1")));
        assert!(enabled_value(Some("true")));
        assert!(enabled_value(Some("on")));
    }
}
