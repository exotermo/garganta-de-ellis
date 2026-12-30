// Compact, regularized phase screen in portal coordinates. Artistic, not a GR solution.
// Reference implementation and finite-difference tests: portal-render::rift.
fn rift_displacement(q: vec2<f32>) -> vec2<f32> {
    let radius2=dot(q,q);let support2=u.rift_lens.w*u.rift_lens.w;
    if u.rift_lens.x<.5 || u.portal.z<=.00001 || radius2>=support2 {return vec2(0.);}
    let core2=u.rift_lens.z*u.rift_lens.z;
    let w=1.-radius2/support2;let window=w*w*w;
    let logarithm=log(1.+radius2/core2);
    let k=u.rift_lens.y*sqrt(u.portal.z);
    let gradient=q*k*(window/(radius2+core2)-3.*w*w*logarithm/support2);
    let radius=sqrt(radius2);let t=u.camera_time.w;
    let motion=sqrt(u.portal.z)*window;
    let twist=u.rift_shape.x*motion*sin(1.8*t+4.*radius);
    let ripple=u.rift_shape.y*motion*sin(22.*radius-7.*t)*exp(-pow((radius-1.)/.6,2.))/sqrt(radius2+core2);
    let delta=-gradient+vec2(-q.y,q.x)*twist+q*ripple;
    return delta*min(1.,.45/max(length(delta),.000000000001));
}
fn rupture_width() -> f32 {
    if u.rift_lens.x<.5 {return 1.;}
    return mix(u.rift_shape.z,1.,smoothstep(.04,.85,u.portal.z));
}
fn rupture_coordinates(q: vec2<f32>) -> vec2<f32> {
    if u.rift_lens.x<.5 {return q;}
    let width=rupture_width();let t=u.camera_time.w;
    let jagged=.055*(1.-width)*(sin(q.y*19.+t*1.4)+.35*sin(q.y*43.-t*2.1))*max(1.-q.y*q.y,0.);
    return vec2((q.x-jagged)/width,q.y);
}
// Keep foreground solids straight. Bend only the view behind the rupture plane.
// A bent ray may start at the throat; `origin` is where `hit.distance` is measured from.
struct RiftRay { origin: vec3<f32>, direction: vec3<f32>, hit: Hit };
fn rift_at(o: vec3<f32>, d: vec3<f32>, original: Hit, center: vec3<f32>, normal: vec3<f32>, right: vec3<f32>, up: vec3<f32>) -> RiftRay {
    let straight=RiftRay(o,d,original);
    if u.rift_lens.x<.5 || u.portal.z<=.00001 || u.entry_normal.w<.5 {return straight;}
    let denominator=dot(d,normal);
    // A mouth is active only from the side its normal points toward.
    if denominator>=-.00001 {return straight;}
    let distance=dot(center-o,normal)/denominator;
    if distance<=.001 || original.distance<distance-.002 {return straight;}
    let scale=sqrt(u.portal.z);let axes=u.portal.xy*scale;
    let relative=o+d*distance-center;
    let q=vec2(dot(relative,right),dot(relative,up))/axes;
    let delta=rift_displacement(q);
    if dot(delta,delta)<.000000000001 {return straight;}
    // Connected views use the same rigid ray mapping as the body. The artistic
    // lens can fold coordinates, so keep it outside the active opening.
    // Guard both endpoints: a warped wall ray must not sample a second copy of
    // the destination. 1.1 includes the largest animated edge wave (0.065).
    if u.network_phase.x>.5 && (length(rupture_coordinates(q))<=1.1 || length(rupture_coordinates(q+delta))<=1.1) {return straight;}
    let bent_point=center+right*(q.x+delta.x)*axes.x+up*(q.y+delta.y)*axes.y;
    let ray=normalize(bent_point-o);
    let bent_distance=dot(center-o,normal)/dot(ray,normal);
    let bent_hit=scene_hit(o,ray);
    if bent_hit.distance<bent_distance-.002 {return straight;}
    return RiftRay(o,ray,bent_hit);
}
fn rift_ray(o: vec3<f32>, d: vec3<f32>, original: Hit) -> RiftRay {
    // Ellis lens (family 58) unless the artistic phase screen is selected.
    if u.rift_lens.x<.5 {return RiftRay(o,d,original);}
    if u.mouth_info.w>.5 {return ellis_ray(o,d,original);}
    if u.network_phase.x>.5 {
        let a=dot(u.portal_center.xyz-o,u.entry_normal.xyz)/dot(d,u.entry_normal.xyz);
        let b=dot(u.exit_center.xyz-o,u.exit_normal.xyz)/dot(d,u.exit_normal.xyz);
        if b>.001 && (a<=.001 || b<a) {return rift_at(o,d,original,u.exit_center.xyz,u.exit_normal.xyz,u.exit_right.xyz,u.exit_up.xyz);}
    }
    return rift_at(o,d,original,u.portal_center.xyz,u.entry_normal.xyz,u.entry_right.xyz,u.entry_up.xyz);
}
