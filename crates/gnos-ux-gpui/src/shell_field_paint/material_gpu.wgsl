// ADR-026 / V-009: optional GPU path for the material law.
// Same law as material_pixel (shell_field_paint.rs); CPU image stays the default.
struct Params {
    size: vec4<f32>,      // w, h, opacity, blur
    light: vec4<f32>,     // light, angle_rad, grain, glass
    edge_ink: vec4<f32>,  // edge, ink.r, ink.g, ink.b
    tint: vec4<f32>,      // rgb, unused
    dot: vec4<f32>,       // rgba
    wp0: vec4<f32>,
    wp1: vec4<f32>,
    wp2: vec4<f32>,
    wp3: vec4<f32>,
    wp4: vec4<f32>,
    wp5: vec4<f32>,
    photo: vec4<f32>,     // w, h, has, 0
};

@group(0) @binding(0) var<uniform> p: Params;
@group(0) @binding(1) var<storage, read> geom: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read> photo_buf: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> out_px: array<vec4<f32>>;

fn clamp01(v: f32) -> f32 { return clamp(v, 0.0, 1.0); }

fn mix3(a: vec3<f32>, b: vec3<f32>, t: f32) -> vec3<f32> { return a + (b - a) * t; }

fn saturate3(c: vec3<f32>) -> vec3<f32> {
    let s = 1.2;
    return vec3<f32>(
        clamp01((0.213 + 0.787 * s) * c.x + (0.715 - 0.715 * s) * c.y + (0.072 - 0.072 * s) * c.z),
        clamp01((0.213 - 0.213 * s) * c.x + (0.715 + 0.285 * s) * c.y + (0.072 - 0.072 * s) * c.z),
        clamp01((0.213 - 0.213 * s) * c.x + (0.715 - 0.715 * s) * c.y + (0.072 + 0.928 * s) * c.z),
    );
}

fn pool(under: vec3<f32>, q: vec2<f32>, at: vec2<f32>, size: vec2<f32>, stop: f32, colour: vec3<f32>) -> vec3<f32> {
    let w = p.size.x;
    let h = p.size.y;
    let dx = (q.x - at.x * w) / (size.x * w);
    let dy = (q.y - at.y * h) / (size.y * h);
    let a = 1.0 - clamp01(sqrt(dx * dx + dy * dy) / stop);
    return mix3(under, colour, a);
}

fn wallpaper_at(q: vec2<f32>) -> vec3<f32> {
    let w = p.size.x;
    let h = p.size.y;
    let th = 160.0 * 3.14159265 / 180.0;
    let dir = vec2<f32>(sin(th), -cos(th));
    let line = abs(w * dir.x) + abs(h * dir.y);
    let t = clamp01(((q.x - w * 0.5) * dir.x + (q.y - h * 0.5) * dir.y) / line + 0.5);
    var rgb: vec3<f32>;
    if (t < 0.6) {
        rgb = mix3(p.wp3.xyz, p.wp4.xyz, t / 0.6);
    } else {
        rgb = mix3(p.wp4.xyz, p.wp5.xyz, (t - 0.6) / 0.4);
    }
    rgb = pool(rgb, q, vec2<f32>(0.55, 0.20), vec2<f32>(0.40, 0.40), 0.70, p.wp2.xyz);
    rgb = pool(rgb, q, vec2<f32>(0.80, 0.70), vec2<f32>(0.50, 0.60), 0.65, p.wp1.xyz);
    rgb = pool(rgb, q, vec2<f32>(0.18, 0.30), vec2<f32>(0.60, 0.70), 0.60, p.wp0.xyz);
    let cell = vec2<f32>(22.0, 26.0);
    let mx = q.x - cell.x * floor(q.x / cell.x) - cell.x * 0.5;
    let my = q.y - cell.y * floor(q.y / cell.y) - cell.y * 0.5;
    let sharp = 1.0 - clamp01((sqrt(mx * mx + my * my) - 1.4) / 0.2);
    let mean = 3.14159265 * 2.25 / (22.0 * 26.0);
    let da = p.dot.a * mean + (sharp - mean) * clamp01(1.0 - p.size.w / 3.0) * p.dot.a;
    return mix3(rgb, p.dot.xyz, da);
}

fn pcg(v: u32) -> u32 {
    let state = v * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return (word >> 22u) ^ word;
}

fn grain_at(ix: i32, iy: i32) -> f32 {
    let v = bitcast<u32>(ix) + pcg(bitcast<u32>(iy));
    return f32(pcg(v)) / 4294967295.0 * 2.0 - 1.0;
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let w = u32(p.size.x);
    let h = u32(p.size.y);
    if (id.x >= w || id.y >= h) { return; }
    let idx = id.y * w + id.x;
    let g = geom[idx];
    let f = g.x;
    let n = vec2<f32>(g.y, g.z);
    let qx = f32(id.x) + 0.5;
    let qy = f32(id.y) + 0.5;
    let cover = clamp01(0.5 + f);
    let line = clamp01(0.5 + (0.5 - abs(f)));
    var outv = vec4<f32>(0.0, 0.0, 0.0, 0.0);
    if (cover > 0.0) {
        let rim = clamp01(1.0 - f / 18.0);
        let gr = rim * rim * p.light.w;
        let q = vec2<f32>(qx + n.x * gr, qy + n.y * gr);
        var ground: vec3<f32>;
        if (p.photo.z > 0.5) {
            let pw = i32(p.photo.x);
            let ph = i32(p.photo.y);
            let sx = clamp(i32(floor(q.x)), 0, max(pw, 1) - 1);
            let sy = clamp(i32(floor(q.y)), 0, max(ph, 1) - 1);
            ground = photo_buf[u32(sy) * u32(max(pw, 1)) + u32(sx)].xyz;
        } else {
            ground = wallpaper_at(q);
        }
        var rgb = saturate3(ground);
        let op = p.size.z;
        rgb = vec3<f32>(
            p.tint.x * op + rgb.x * (1.0 - op),
            p.tint.y * op + rgb.y * (1.0 - op),
            p.tint.z * op + rgb.z * (1.0 - op),
        );
        let th = p.light.y;
        let face = max(n.x * sin(th) - n.y * cos(th), 0.0);
        let l = p.light.x * face * clamp01(1.0 - f / 8.0);
        rgb = mix3(rgb, p.edge_ink.yzw, 0.5 * l);
        let gn = grain_at(i32(floor(qx)), i32(floor(qy))) * p.light.z;
        rgb = vec3<f32>(clamp01(rgb.x + gn), clamp01(rgb.y + gn), clamp01(rgb.z + gn));
        outv = vec4<f32>(rgb.r * cover, rgb.g * cover, rgb.b * cover, cover);
    }
    if (line > 0.0) {
        let ea = p.edge_ink.x * line;
        let e = vec4<f32>(p.edge_ink.y * ea, p.edge_ink.z * ea, p.edge_ink.w * ea, ea);
        outv = vec4<f32>(
            e.x + outv.x * (1.0 - e.w),
            e.y + outv.y * (1.0 - e.w),
            e.z + outv.z * (1.0 - e.w),
            e.w + outv.w * (1.0 - e.w),
        );
    }
    out_px[idx] = outv;
}
