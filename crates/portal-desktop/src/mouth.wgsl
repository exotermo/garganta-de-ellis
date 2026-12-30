// Open mouths: where the molded mark wets the scene (family 57) and the light of its film
// (family 58). CPU reference: portal-render::mouth_optics.
const MOUTH_STRIDE: u32 = 9u;
// Ripple wavelengths on the film, metres.
const RIPPLE_LAMBDA = vec3<f32>(.30,.17,.11);
struct Mouth {
    center: vec3<f32>, aperture: f32,
    dir: vec3<f32>, depth: f32,
    right: vec3<f32>, a: f32,
    up: vec3<f32>, b: f32,
    age: f32, drape: f32, paired: f32, stage: f32,
    exit_center: vec3<f32>, exit_right: vec3<f32>, exit_up: vec3<f32>, exit_normal: vec3<f32>,
};
fn mouth_count() -> u32 { return u32(u.mouth_info.x); }
fn mouth_at(k: u32) -> Mouth {
    let i=k*MOUTH_STRIDE;
    let m0=u.mouths[i];let m1=u.mouths[i+1u];let m2=u.mouths[i+2u];let m3=u.mouths[i+3u];let m4=u.mouths[i+4u];
    var m: Mouth;
    m.center=m0.xyz;m.aperture=m0.w;m.dir=m1.xyz;m.depth=m1.w;m.right=m2.xyz;m.a=m2.w;m.up=m3.xyz;m.b=m3.w;
    m.age=m4.x;m.drape=m4.y;m.paired=m4.z;m.stage=m4.w;
    m.exit_center=u.mouths[i+5u].xyz;m.exit_right=u.mouths[i+6u].xyz;m.exit_up=u.mouths[i+7u].xyz;m.exit_normal=u.mouths[i+8u].xyz;
    return m;
}
// While opening, the short axis grows from the slit (family 40) to the full ellipse.
fn mouth_slit(s: f32) -> f32 { return mix(u.rift_shape.z,1.,smoothstep(.04,.85,s)); }
// Coordinates in the cross-section plane, normalized: |q| <= 1 inside the mouth.
fn mouth_q(m: Mouth, x: vec3<f32>) -> vec2<f32> {
    let r=x-m.center;let s=sqrt(max(m.aperture,.00001));
    return vec2(dot(r,m.right)/(m.a*s*mouth_slit(m.aperture)),dot(r,m.up)/(m.b*s));
}
// Whether x, on a face of outward normal n, is wet by the mark (`margin` widens the
// ellipse for the rim). A molded mark also needs a free way back toward the device.
fn mouth_wets(m: Mouth, x: vec3<f32>, n: vec3<f32>, margin: f32) -> bool {
    if m.aperture<=.00001 || dot(n,m.dir)>=-.0001 {return false;}
    let along=dot(x-m.center,m.dir);
    if abs(along)>m.depth {return false;}
    let q=mouth_q(m,x);
    if dot(q,q)>(1.+margin)*(1.+margin) {return false;}
    if m.drape<.5 {return true;}
    let back=world_hit(x+n*.002,-m.dir);
    return back.distance>=along+m.depth-.002;
}
// Frame of the mark on a face: its normal, and the cross-section `up` projected on it.
fn mouth_local_up(m: Mouth, n: vec3<f32>) -> vec3<f32> {
    let up=m.up-n*dot(m.up,n);
    if length(up)>.000001 {return normalize(up);}
    return normalize(cross(n,m.right));
}
// Into the mouth: the cross-section coordinates of x map to the exit, the direction maps
// through the local frame of the face. The same rule moves the body (player.rs).
fn mouth_connected_view(m: Mouth, x: vec3<f32>, n: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let r=x-m.center;let sx=u.portal.x/m.a;let sy=u.portal.y/m.b;
    let exit=m.exit_center-m.exit_right*(dot(r,m.right)*sx)+m.exit_up*(dot(r,m.up)*sy);
    let up=mouth_local_up(m,n);let right=cross(up,n);
    let ray=normalize(-m.exit_right*dot(d,right)+m.exit_up*dot(d,up)-m.exit_normal*dot(d,n));
    let start=exit+ray*.004;
    return surface_color(start,ray,scene_hit(start,ray));
}
// Back from the exit: the jet line through the matching cross-section point finds the face.
fn mouth_exit_view(m: Mouth, y: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let r=y-m.exit_center;let sx=u.portal.x/m.a;let sy=u.portal.y/m.b;
    let q=m.center-m.right*(dot(r,m.exit_right)/sx)+m.up*(dot(r,m.exit_up)/sy);
    var x=q;var n=-m.dir;
    if m.drape>.5 {
        let behind=q-m.dir*m.depth;let h=world_hit(behind,m.dir);
        if h.material==0. {return environment_light(d);}
        x=behind+m.dir*h.distance;n=h.normal;
    }
    let up=mouth_local_up(m,n);let right=cross(up,n);
    let ray=normalize(-right*dot(d,m.exit_right)+up*dot(d,m.exit_up)-n*dot(d,m.exit_normal));
    let start=x+n*.004;
    return surface_color(start,ray,scene_hit(start,ray));
}
// Without a connected exit, the cached Ellis sky (families 14–16).
fn mouth_sky(q: vec2<f32>) -> vec3<f32> {
    let radius=length(q);
    let depth=select(0.,u.rift_shape.w,u.rift_lens.x>.5);
    let throat=q/sqrt(1.+depth*max(1.-radius*radius,0.));
    let uv=clamp(throat*.48+.5,vec2(.005),vec2(.995));
    return textureSampleLevel(ellis_atlas,linear_sampler,vec2((uv.x+u.environment.y)/3.,uv.y),0.).rgb;
}
// Airy reflectance of a free film (index n, thickness h) at wavelength l, s and p averaged.
fn film_reflectance(cos_i: f32, h: f32, l: f32, n: f32) -> f32 {
    let ci=clamp(cos_i,.000001,1.);let ct=sqrt(max(1.-(1.-ci*ci)/(n*n),0.));
    let rs=(ci-n*ct)/(ci+n*ct);let rp=(n*ci-ct)/(n*ci+ct);
    let phase=sin(6.2831853*n*h*ct/l);let s=phase*phase;
    let r2s=rs*rs;let r2p=rp*rp;
    return .5*(4.*r2s*s/((1.-r2s)*(1.-r2s)+4.*r2s*s)+4.*r2p*s/((1.-r2p)*(1.-r2p)+4.*r2p*s));
}
// Flexural waves of the free film from the impact: speed c, damping per wavelength.
// Returns the slope dw/dr along the radius from the mark, in m/m.
fn mouth_ripple_slope(m: Mouth, radius: f32) -> f32 {
    let c=u.mouth_info.z;let t=m.age;
    if c<=0. || t<0. {return 0.;}
    var slope=0.;
    for(var i=0u;i<3u;i++) {
        let l=RIPPLE_LAMBDA[i];let k=6.2831853/l;
        // Amplitude 2 mm at 30 cm, scaled with the wavelength; the front travels at c.
        let amplitude=.002*l/.3*exp(-u.mouth_damp[i]*t);
        let front=smoothstep(0.,l,c*t-radius);
        slope+=amplitude*k*cos(k*(radius-c*t))*front;
    }
    return slope;
}
// Light of the open mouth: thin-film reflection of the room, transmission of the throat,
// a meniscus at the rim and a faint glow of the fictional field.
fn mouth_membrane(m: Mouth, p: vec3<f32>, n0: vec3<f32>, d: vec3<f32>, q: vec2<f32>, throat: vec3<f32>, base: vec3<f32>) -> vec3<f32> {
    let radius=length(q);let aa=max(fwidth(radius),.001);
    let mask=1.-smoothstep(1.-aa,1.+aa,radius);
    var n=n0;if dot(n,-d)<0. {n=-n;}
    // Ripples tilt the film normal along the radius from the mark.
    let r=p-m.center;let plane=vec2(dot(r,m.right),dot(r,m.up));let rm=length(plane);
    if rm>.0001 {
        let radial=(m.right*plane.x+m.up*plane.y)/rm;
        let tangent=radial-n*dot(radial,n);
        n=normalize(n-tangent*mouth_ripple_slope(m,rm));
    }
    let ci=clamp(dot(n,-d),0.,1.);let ior=u.material.x;let h=u.mouth_info.y;
    let reflectance=vec3(film_reflectance(ci,h,650e-9,ior),film_reflectance(ci,h,550e-9,ior),film_reflectance(ci,h,450e-9,ior));
    let ct=sqrt(max(1.-(1.-ci*ci)/(ior*ior),.0001));
    let absorbed=exp(-u.absorption.xyz*h/ct);
    let bounce=reflect(d,n);let origin=p+n*.003;
    let room=surface_color(origin,bounce,scene_hit(origin,bounce));
    var film=reflectance*room+(vec3(1.)-reflectance)*absorbed*throat;
    // Meniscus: the film meets the face over the capillary length and bends toward it,
    // so it mirrors light from a wide fan of directions.
    let width=max(u.mouth_damp.w/(min(m.a,m.b)*sqrt(max(m.aperture,.00001))),aa*1.5);
    let band=exp(-pow((1.-radius)/width,2.));
    let outward=normalize(m.right*q.x*m.b+m.up*q.y*m.a);
    let bent=normalize(n+(outward-n*dot(outward,n))*1.6);
    let meniscus=environment_light(reflect(d,bent))*(.35+.65*pow(1.-clamp(dot(bent,-d),0.,1.),3.));
    film=mix(film,meniscus+film*.4,band*mask);
    // Faint glow of the fictional field along the rim (a project choice, not optics).
    let glow=vec3(.10,.75,.68)*exp(-pow((radius-1.)/.025,2.))*.18*sqrt(max(m.aperture,0.));
    return mix(base,film,mask)+glow;
}
fn mouth_color(m: Mouth, p: vec3<f32>, n: vec3<f32>, d: vec3<f32>, base: vec3<f32>) -> vec3<f32> {
    let q=mouth_q(m,p);
    var throat=mouth_sky(q);
    if m.paired>.5 && u.network_phase.x>.5 {throat=mouth_connected_view(m,p,n,d);}
    return mouth_membrane(m,p,n,d,q,throat,base);
}
// The exit seen from its own side: the same film over the view back onto the terrain.
fn mouth_exit_color(m: Mouth, y: vec3<f32>, n: vec3<f32>, d: vec3<f32>, base: vec3<f32>) -> vec3<f32> {
    let r=y-m.exit_center;let s=sqrt(max(m.aperture,.00001));
    let q=vec2(dot(r,m.exit_right)/(u.portal.x*s*mouth_slit(m.aperture)),dot(r,m.exit_up)/(u.portal.y*s));
    if dot(d,m.exit_normal)>=0. || dot(q,q)>1.13 {return base;}
    let throat=mouth_exit_view(m,y,d);
    var flat=m;flat.center=m.exit_center;flat.right=m.exit_right;flat.up=m.exit_up;flat.a=u.portal.x;flat.b=u.portal.y;
    return mouth_membrane(flat,y,n,d,q,throat,base);
}
// Bending of light by the Ellis throat outside the mouth: alpha = 2K(1/rho) - pi.
fn elliptic_k(k: f32) -> f32 {
    var a=1.;var b=sqrt(max(1.-k*k,0.));
    for(var i=0;i<8;i++) {let next=.5*(a+b);b=sqrt(a*b);a=next;}
    return 1.5707963/a;
}
// The deflection accumulates along the ray as (1 + z/sqrt(z^2 + b^2))/2 around the plane of
// closest approach (impact parameter b), so a source at signed depth z behind the plane is
// seen displaced toward the throat by alpha*(z + sqrt(z^2 + b^2))/2: nothing far in front,
// alpha*b/2 on the plane, alpha*z far behind.
fn ellis_ray(o: vec3<f32>, d: vec3<f32>, original: Hit) -> RiftRay {
    var nearest=1000.;var found=false;var center=vec3(0.);var point=vec3(0.);var rho=0.;var size=0.;
    // Each open mouth bends light at its cross-section plane and, when paired, at its exit.
    for(var e=0u;e<2u*mouth_count();e++) {
        var m=mouth_at(e/2u);
        if m.aperture<=.00001 {continue;}
        if e%2u==1u {
            if m.paired<.5 || u.network_phase.x<.5 {continue;}
            m.center=m.exit_center;m.dir=-m.exit_normal;m.right=m.exit_right;m.up=m.exit_up;
            m.a=u.portal.x;m.b=u.portal.y;m.drape=0.;m.depth=.003;
        }
        let normal=-m.dir;let denom=dot(d,normal);
        // The throat bends light only on the side the mark faces.
        if denom>=-.00001 {continue;}
        let t=dot(m.center-o,normal)/denom;
        if t<=.001 || t>=nearest {continue;}
        let x=o+d*t;let s=sqrt(m.aperture);
        let q=vec2(dot(x-m.center,m.right)/(m.a*s),dot(x-m.center,m.up)/(m.b*s));
        // In units of the throat radius, which the mouth exceeds by `throat_ratio`.
        let radius=length(q);
        if radius<=1. || radius*u.mouth_info.w>20. {continue;}
        nearest=t;found=true;center=m.center;point=x;rho=radius;size=length(x-m.center);
    }
    if !found {return RiftRay(o,d,original);}
    // Joined to the rigid map inside the mouth over 1 < rho < 1.6 and faded out over the
    // last stretch of the support, instead of cutting at either edge (project choice).
    let r=rho*u.mouth_info.w;
    let alpha=(2.*elliptic_k(1./r)-3.14159265)*smoothstep(1.,1.6,rho)*(1.-smoothstep(12.,20.,r));
    let z=original.distance-nearest;
    let shift=alpha*.5*(z+sqrt(z*z+size*size));
    let source=o+d*original.distance;
    let toward=center-point;let across=toward-d*dot(toward,d);
    if length(across)<.000001 {return RiftRay(o,d,original);}
    let seen=source+normalize(across)*min(shift,.9*length(across));
    let ray=normalize(seen-o);
    return RiftRay(o,ray,scene_hit(o,ray));
}
