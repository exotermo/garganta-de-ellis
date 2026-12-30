// Bidirectional one-hop view into the same world the capsule occupies.
// surface_color excludes portals: WGSL has no recursive ray tracing.
fn connected_view(point: vec3<f32>, direction: vec3<f32>, from_exit: bool) -> vec3<f32> {
    let ar=select(-u.entry_right.xyz,u.exit_right.xyz,from_exit);
    let au=select(u.entry_up.xyz,u.exit_up.xyz,from_exit);
    let an=select(u.entry_normal.xyz,u.exit_normal.xyz,from_exit);
    let ac=select(u.portal_center.xyz,u.exit_center.xyz,from_exit);
    let br=select(u.exit_right.xyz,-u.entry_right.xyz,from_exit);
    let bu=select(u.exit_up.xyz,u.entry_up.xyz,from_exit);
    let bn=select(u.exit_normal.xyz,u.entry_normal.xyz,from_exit);
    let bc=select(u.exit_center.xyz,u.portal_center.xyz,from_exit);
    let relative=point-ac;
    let origin=bc-br*dot(relative,ar)+bu*dot(relative,au)-bn*dot(relative,an);
    let ray=normalize(-br*dot(direction,ar)+bu*dot(direction,au)-bn*dot(direction,an));
    let start=origin+ray*.004;
    return surface_color(start,ray,scene_hit(start,ray));
}
