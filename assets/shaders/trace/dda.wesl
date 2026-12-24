override WG_X: u32 = 8;
override WG_Y: u32 = 8;


@compute @workgroup_size(WG_X, WG_Y)
fn main() {}
