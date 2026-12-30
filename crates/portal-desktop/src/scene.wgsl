// All distances in meters; camera depth is linear forward distance.
struct VisualState {
    camera_time: vec4<f32>, right_focal: vec4<f32>, up_aspect: vec4<f32>, forward_charge: vec4<f32>,
    screen: vec4<f32>, wall_center: vec4<f32>, wall_normal: vec4<f32>, wall_right: vec4<f32>, wall_up: vec4<f32>,
    portal_center: vec4<f32>, portal: vec4<f32>, emitter: vec4<f32>, aim_fill: vec4<f32>,
    material: vec4<f32>, absorption: vec4<f32>, environment: vec4<f32>, resources: vec4<f32>,
    rift_lens: vec4<f32>, rift_shape: vec4<f32>,
    network_phase: vec4<f32>, exit_right: vec4<f32>, exit_up: vec4<f32>, exit_normal: vec4<f32>,
    exit_center: vec4<f32>, exit_size: vec4<f32>, device: vec4<f32>,
    entry_right: vec4<f32>, entry_up: vec4<f32>, entry_normal: vec4<f32>,
    boxes: array<vec4<f32>,64>,
    // Open mouths (families 57 and 58): count, film thickness, wave speed, lens mode;
    // damping of the three ripple wavelengths and the meniscus width; 9 vectors each.
    mouth_info: vec4<f32>, mouth_damp: vec4<f32>,
    mouths: array<vec4<f32>,72>,
};
@group(0) @binding(0) var<uniform> u: VisualState;
struct FullscreenOut { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn fullscreen(@builtin(vertex_index) i: u32) -> FullscreenOut {
    let p = array<vec2<f32>,3>(vec2(-1.,-1.),vec2(3.,-1.),vec2(-1.,3.))[i];
    var o: FullscreenOut; o.position=vec4(p,0.,1.);o.uv=vec2(p.x*.5+.5,.5-p.y*.5);return o;
}
fn view_ray(uv: vec2<f32>) -> vec3<f32> { return normalize(vec3((uv.x*2.-1.)*u.up_aspect.w/u.right_focal.w,(1.-uv.y*2./u.resources.z)/u.right_focal.w,1.)); }
fn world_ray(uv: vec2<f32>) -> vec3<f32> { let r=view_ray(uv);return r.x*u.right_focal.xyz+r.y*u.up_aspect.xyz+r.z*u.forward_charge.xyz; }
fn world_point(uv: vec2<f32>, depth: f32) -> vec3<f32> { let r=view_ray(uv);return u.camera_time.xyz+world_ray(uv)*depth/r.z; }
fn hash(p: vec3<f32>) -> f32 { return fract(sin(dot(p,vec3(127.1,311.7,74.7)))*43758.5453); }
fn noise(p: vec3<f32>) -> f32 {
    let i=floor(p);let f=fract(p);let s=f*f*(3.-2.*f);
    return mix(mix(mix(hash(i),hash(i+vec3(1.,0.,0.)),s.x),mix(hash(i+vec3(0.,1.,0.)),hash(i+vec3(1.,1.,0.)),s.x),s.y),mix(mix(hash(i+vec3(0.,0.,1.)),hash(i+vec3(1.,0.,1.)),s.x),mix(hash(i+vec3(0.,1.,1.)),hash(i+vec3(1.,1.,1.)),s.x),s.y),s.z);
}
fn fbm(p: vec3<f32>) -> f32 { return .57*noise(p)+.28*noise(p*2.03+4.)+.15*noise(p*4.09-3.); }
struct Hit { distance: f32, normal: vec3<f32>, material: f32 };
fn sphere_distance(o: vec3<f32>, d: vec3<f32>, center: vec3<f32>, radius: f32) -> f32 {
    let oc=o-center;let b=dot(oc,d);let det=b*b-dot(oc,oc)+radius*radius;
    if det<0. {return 1000.;} let a=-b-sqrt(det);if a>.001 {return a;}let z=-b+sqrt(det);return select(1000.,z,z>.001);
}
// The room without the handheld device: the jet's own way back from a mark.
fn world_hit(o: vec3<f32>, d: vec3<f32>) -> Hit {
    var h: Hit;h.distance=1000.;h.normal=vec3(0.,1.,0.);h.material=0.;
    if abs(d.y)>.000001 { let t=(u.wall_up.w-o.y)/d.y; if t>.001 && t<h.distance {h.distance=t;h.normal=vec3(0.,1.,0.);h.material=1.;} }
    let denom=dot(d,u.wall_normal.xyz);
    if u.wall_right.w>.5 && abs(denom)>.000001 {
        let t=dot(u.wall_center.xyz-o,u.wall_normal.xyz)/denom;let p=o+t*d-u.wall_center.xyz;
        if t>.001 && t<h.distance && abs(dot(p,u.wall_right.xyz))<=u.wall_center.w && abs(dot(p,u.wall_up.xyz))<=u.wall_normal.w {h.distance=t;h.normal=select(-u.wall_normal.xyz,u.wall_normal.xyz,denom<0.);h.material=2.;}
    }
    let exit_denom=dot(d,u.exit_normal.xyz);
    if u.exit_center.w>.5 && abs(exit_denom)>.000001 {
        let t=dot(u.exit_center.xyz-o,u.exit_normal.xyz)/exit_denom;let p=o+t*d-u.exit_center.xyz;
        if t>.001 && t<h.distance && abs(dot(p,u.exit_right.xyz))<=u.exit_size.x && abs(dot(p,u.exit_up.xyz))<=u.exit_size.y {h.distance=t;h.normal=select(-u.exit_normal.xyz,u.exit_normal.xyz,exit_denom<0.);h.material=6.;}
    }
    for(var i=0u;i<u32(u.environment.z);i++) {
        let lo=u.boxes[i*2u].xyz;let hi=u.boxes[i*2u+1u].xyz;
        // Parallel slabs are handled explicitly: avoid 0*infinity on box faces.
        var near=-1000.;var far=1000.;var n=vec3(0.);var valid=true;
        for(var axis=0u;axis<3u;axis++) {
            if abs(d[axis])<.000001 {if o[axis]<lo[axis] || o[axis]>hi[axis] {valid=false;}}
            else {let a=(lo[axis]-o[axis])/d[axis];let b=(hi[axis]-o[axis])/d[axis];let t=min(a,b);if t>near {near=t;n=vec3(0.);n[axis]=-sign(d[axis]);}far=min(far,max(a,b));}
        }
        if valid && near<=far && near>.001 && near<h.distance {h.distance=near;h.normal=n;h.material=3.;}
    }
    return h;
}
fn scene_hit(o: vec3<f32>, d: vec3<f32>) -> Hit {
    var h=world_hit(o,d);
    device_hit(o,d,&h);
    return h;
}
fn environment_light(d: vec3<f32>) -> vec3<f32> {
    let sky=mix(vec3(.014,.027,.055),vec3(.18,.29,.38),clamp(d.y*.5+.5,0.,1.));
    let strip=pow(max(dot(d,normalize(vec3(-.5,.8,-.2))),0.),90.);
    let warm=pow(max(dot(d,normalize(vec3(.8,.25,.4))),0.),45.);
    return sky+vec3(6.,8.,9.)*strip+vec3(2.,.65,.25)*warm;
}
// Fictional handheld device: square barrel, transparent charge cell, boxy receiver,
// raked pistol grip and a tilted top screen. Local frame in meters: x right, y up,
// z along the barrel, origin at the muzzle (u.emitter).
// The frame depends only on the barrel (world vertical), never on the viewing camera.
struct DeviceFrame { right: vec3<f32>, up: vec3<f32>, forward: vec3<f32> };
fn device_frame() -> DeviceFrame {
    var f: DeviceFrame;f.forward=normalize(u.aim_fill.xyz);
    var r=cross(vec3(0.,1.,0.),f.forward);if dot(r,r)<.000001 {r=cross(u.up_aspect.xyz,f.forward);}
    f.right=normalize(r);f.up=cross(f.forward,f.right);return f;
}
const CHAMBER_CENTER=vec3(0.,-.002,-.19);const CHAMBER_HALF=vec3(.036,.034,.052);
const SCREEN_HALF=.037;const HOUSING_HALF=vec3(.045,.045,.008);
// Screen axes as columns: across (right), along (up and forward), normal (towards the shooter).
// The housing leans 32 degrees forward of vertical, so its rear face looks back and up.
fn screen_axes(f: DeviceFrame) -> mat3x3<f32> {
    return mat3x3(f.right,normalize(f.up*.85+f.forward*.53),normalize(f.up*.53-f.forward*.85));
}
fn screen_housing(f: DeviceFrame) -> vec3<f32> {
    return u.emitter.xyz+f.up*.040-f.forward*.355+screen_axes(f)[1]*HOUSING_HALF.y;
}
// Oriented box: columns of `axes` are its unit axes. Returns world normal and distance.
fn box_hit(o: vec3<f32>, d: vec3<f32>, center: vec3<f32>, axes: mat3x3<f32>, half: vec3<f32>) -> vec4<f32> {
    let lo=(o-center)*axes;let ld=d*axes;
    var near=-1000.;var far=1000.;var n=vec3(0.);
    for(var axis=0u;axis<3u;axis++) {
        if abs(ld[axis])<.000001 {if abs(lo[axis])>half[axis] {return vec4(0.,0.,0.,1000.);}}
        else {let a=(-half[axis]-lo[axis])/ld[axis];let b=(half[axis]-lo[axis])/ld[axis];let t=min(a,b);if t>near {near=t;n=vec3(0.);n[axis]=-sign(ld[axis]);}far=min(far,max(a,b));}
    }
    if near>far || near<=.001 {return vec4(0.,0.,0.,1000.);}
    return vec4(axes*n,near);
}
fn try_box(h: ptr<function,Hit>, o: vec3<f32>, d: vec3<f32>, center: vec3<f32>, axes: mat3x3<f32>, half: vec3<f32>, material: f32) -> bool {
    let b=box_hit(o,d,center,axes,half);
    if b.w<(*h).distance {(*h).distance=b.w;(*h).normal=b.xyz;(*h).material=material;return true;}
    return false;
}
// Materials: 4 charge cell, 5 metal, 7 polymer, 8 display.
fn device_hit(o: vec3<f32>, d: vec3<f32>, h: ptr<function,Hit>) {
    let f=device_frame();let m=mat3x3(f.right,f.up,f.forward);let e=u.emitter.xyz;
    try_box(h,o,d,e+m*vec3(0.,0.,-.07),m,vec3(.017,.017,.065),5.);
    try_box(h,o,d,e+m*vec3(0.,0.,-.016),m,vec3(.023,.023,.012),5.);
    try_box(h,o,d,e+m*CHAMBER_CENTER,m,CHAMBER_HALF,4.);
    try_box(h,o,d,e+m*vec3(0.,0.,-.136),m,vec3(.042,.040,.005),5.);
    try_box(h,o,d,e+m*vec3(0.,0.,-.244),m,vec3(.042,.040,.005),5.);
    try_box(h,o,d,e+m*vec3(0.,0.,-.31),m,vec3(.042,.040,.065),7.);
    try_box(h,o,d,e+m*vec3(0.,-.048,-.215),m,vec3(.032,.010,.085),7.);
    // Pistol grip raked 15 degrees back; the metal cap at its base closes the CO2 well.
    let gu=normalize(f.up*.966+f.forward*.259);let gm=mat3x3(f.right,gu,cross(f.right,gu));
    let grip_top=e+m*vec3(0.,-.035,-.335);
    try_box(h,o,d,grip_top-gu*.068,gm,vec3(.027,.068,.033),7.);
    try_box(h,o,d,grip_top-gu*.140,gm,vec3(.029,.006,.035),5.);
    try_box(h,o,d,e+m*vec3(0.,-.106,-.262),m,vec3(.006,.005,.048),7.);
    try_box(h,o,d,e+m*vec3(0.,-.080,-.217),m,vec3(.006,.026,.005),7.);
    try_box(h,o,d,e+m*vec3(0.,-.078,-.262),m,vec3(.004,.018,.004),5.);
    let s=screen_axes(f);let c=screen_housing(f);
    if try_box(h,o,d,c,s,HOUSING_HALF,7.) {
        let q=(o+d*(*h).distance-c)*s;
        if dot((*h).normal,s[2])>.99 && abs(q.x)<SCREEN_HALF && abs(q.y)<SCREEN_HALF {(*h).material=8.;}
    }
}
