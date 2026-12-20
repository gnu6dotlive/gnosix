# Identity assets

`gnosix-cube-64.png` and `gnosix-cube-128.png` are the Gnosix cube from the Gnosix design system's
v2 identity (`assets/identity/gnosix-cube-mid-alpha.svg` in `gnosix.ds`, adopted 2026-12-20): a
vector-native master, the mid size (48 to 255 px on screen) on a transparent ground. These two
files are that master rendered at 64 and 128 px by `rsvg-convert`, alpha kept.

- Master SVG sha256: `7901d6eda96c850075166ebf2fb44fc31e34a719d84d69b5a3923c3182403fe1`
- `gnosix-cube-64.png` sha256: `1c1895e021d4e3240679df1739e47221f7774566aa8090e588c16078efe00560`
- `gnosix-cube-128.png` sha256: `9479a6c63784e578ab9eb4c0b16a353924d97797f8527b36196b5712114ba0c5`

**DS rule ID-004:** the alpha master goes on a neutral ground. The shell's anthracite material is
one. Over Signal Orange, Royal Blue or Beret Green, use the opaque master instead.

**Used by:** the Session button on the Bar, and its row in the "…" panel (`src/identity.rs`).

The v1 pair (the design system V3.4.1 alpha master, itself an exact SVG wrapper around a raster)
was in this directory from the 26.11 cut to 2026-12-20; its hashes and the retired master are in
the `gnosix.ds` history (`assets/identity/v1/gnosix-cube-alpha.svg`).
