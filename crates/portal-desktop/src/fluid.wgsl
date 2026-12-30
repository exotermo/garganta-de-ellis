struct ParticleOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) center_radius: vec4<f32>,
    @location(1) @interpolate(flat) velocity_age: vec4<f32>,
};
@vertex fn particle_vertex(@builtin(vertex_index) vertex: u32,@location(0) p: vec4<f32>,@location(1) velocity: vec4<f32>) -> ParticleOut {
    let corner=array<vec2<f32>,6>(vec2(-1.,-1.),vec2(1.,-1.),vec2(-1.,1.),vec2(-1.,1.),vec2(1.,-1.),vec2(1.,1.))[vertex];
    let relative=p.xyz-u.camera_time.xyz;
    let center=vec3(dot(relative,u.right_focal.xyz),dot(relative,u.up_aspect.xyz),dot(relative,u.forward_charge.xyz));
    // Conservative projection, then exact ray/sphere intersection in each fragment.
    let z=max(center.z,.001);let radius=p.w;
    let ndc=vec2(center.x*u.right_focal.w/u.up_aspect.w,center.y*u.right_focal.w)/z;
    let extent=radius*u.right_focal.w/max(z-radius,.001)*(1.+length(center.xy)/z);
    var out: ParticleOut;
    let projected=ndc+corner*vec2(extent/u.up_aspect.w,extent);
    out.position=vec4(projected.x,projected.y*u.resources.z+1.-u.resources.z,clamp(z/1000.,0.,.999),1.);
    if center.z<=radius {out.position=vec4(2.,2.,0.,1.);}
    out.center_radius=vec4(center,radius);out.velocity_age=velocity;return out;
}
// x: front eye depth, y: path length, z: ray distance, w: valid.
fn sphere_sample(in: ParticleOut) -> vec4<f32> {
    let ray=view_ray(in.position.xy*u.screen.zw);
    let center=in.center_radius.xyz;let radius=in.center_radius.w;let b=dot(ray,center);
    let closest=center-ray*b;let det=radius*radius-dot(closest,closest);
    if det<=0. {discard;}let front=b-sqrt(det);
    if front<=.001 {discard;}
    return vec4(front*ray.z,2.*sqrt(det),front,1.);
}
struct DepthOut { @location(0) color: vec4<f32>, @builtin(frag_depth) depth: f32 };
@fragment fn particle_depth(in: ParticleOut) -> DepthOut {
    let s=sphere_sample(in);var out: DepthOut;
    out.color=vec4(s.x,length(in.velocity_age.xyz),abs(in.velocity_age.w),1.);out.depth=s.x/1000.;return out;
}
@fragment fn particle_thickness(in: ParticleOut) -> @location(0) vec4<f32> {
    let s=sphere_sample(in);let ray=world_ray(in.position.xy*u.screen.zw);
    let background=scene_hit(u.camera_time.xyz,ray).distance;
    // Clip rear portions at solids. Normalize overlap by represented volume.
    let path=clamp(background-s.z,0.,s.y);
    // A sessile cap (negative age) is exactly the parcel volume once the solid clips it.
    let radius=in.center_radius.w;let volume_weight=select(pow(u.material.z,3.)/(4.1887902*radius*radius*radius),1.,in.velocity_age.w<0.);
    return vec4(path*volume_weight,0.,0.,0.);
}
