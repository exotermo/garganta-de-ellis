@group(0) @binding(1) var depth_image: texture_2d<f32>;
@group(0) @binding(2) var thickness_image: texture_2d<f32>;
@group(0) @binding(3) var ellis_atlas: texture_2d<f32>;
@group(0) @binding(4) var device_screen: texture_2d<f32>;
@group(0) @binding(5) var linear_sampler: sampler;

fn portal_color(p: vec3<f32>, base: vec3<f32>, view_direction: vec3<f32>, from_exit: bool) -> vec3<f32> {
    if u.portal.z<=.00001 {return base;}
    let portal_normal=select(u.entry_normal.xyz,u.exit_normal.xyz,from_exit);
    if dot(view_direction,portal_normal)>=0. {return base;}
    let delta=p-select(u.portal_center.xyz,u.exit_center.xyz,from_exit);
    let portal_right=select(u.entry_right.xyz,u.exit_right.xyz,from_exit);
    let portal_up=select(u.entry_up.xyz,u.exit_up.xyz,from_exit);
    let scale=sqrt(max(u.portal.z,.00001));
    let plane_q=vec2(dot(delta,portal_right)/u.portal.x,dot(delta,portal_up)/u.portal.y)/scale;
    let q=rupture_coordinates(plane_q);
    let radius=length(q);let angle=atan2(q.y,q.x);let t=u.camera_time.w;
    let instability=select(.018,.065,u.portal.w==4. || u.portal.w==6.);
    let wave=instability*(sin(angle*9.-t*7.)*.55+sin(angle*17.+t*11.)*.30+sin(angle*31.-t*15.)*.15);
    let edge=radius-(1.+wave);let aa=max(fwidth(radius),.001);
    let mask=1.-smoothstep(-aa,aa,edge);
    // Small angular advection animates the cached sky, without reintegrating geodesics.
    let bend=.025*sin(t*.7+radius*8.)*(1.-min(radius,1.));
    let rotated=vec2(q.x*cos(bend)-q.y*sin(bend),q.x*sin(bend)+q.y*cos(bend));
    let depth=select(0.,u.rift_shape.w,u.rift_lens.x>.5);
    let throat=rotated/sqrt(1.+depth*max(1.-radius*radius,0.));
    let uv=clamp(throat*.48+.5,vec2(.005),vec2(.995));
    var sky=textureSampleLevel(ellis_atlas,linear_sampler,vec2((uv.x+u.environment.y)/3.,uv.y),0.).rgb;
    if u.network_phase.x>.5 {sky=connected_view(p,view_direction,from_exit);}
    if u.rift_lens.x>.5 && u.network_phase.x<.5 {
        let fringe=.007*exp(-pow((radius-.94)/.16,2.));
        let radial=q/max(radius,.0001);
        let red_uv=clamp(uv+radial*fringe,vec2(.005),vec2(.995));
        let blue_uv=clamp(uv-radial*fringe,vec2(.005),vec2(.995));
        sky.r=textureSampleLevel(ellis_atlas,linear_sampler,vec2((red_uv.x+u.environment.y)/3.,red_uv.y),0.).r;
        sky.b=textureSampleLevel(ellis_atlas,linear_sampler,vec2((blue_uv.x+u.environment.y)/3.,blue_uv.y),0.).b;
        sky*=1.-.38*depth*max(1.-radius,0.);
    }
    let vortex=fbm(vec3(angle*1.2-radius*3.+t*.6,radius*12.-t*1.3,t*.3));
    let tendrils=pow(max(sin(angle*16.+radius*32.-t*5.+vortex*5.),0.),18.);
    let interior=sky*(.7+.5*vortex)+vec3(.025,.14,.17)*tendrils*pow(min(radius,1.),3.);
    let rim=exp(-pow(edge/.018,2.));let halo=exp(-abs(edge)*13.);
    let counter=pow(max(sin(angle*21.+t*9.+vortex*4.),0.),10.);
    let outer=exp(-pow((edge-.045-.024*sin(angle*13.-t*9.))/.012,2.));
    let color=mix(base,interior,mask)+vec3(.18,1.3,1.15)*(rim*4.+halo*.28)+vec3(.65,.12,1.1)*outer*(.3+counter)*1.7;
    let spark=pow(max(sin(angle*67.-t*6.+floor(angle*10.)),0.),70.)*exp(-pow((edge-.08-.045*sin(angle*37.+t*2.))/.009,2.));
    let impact_age=u.portal_center.w;let ring_radius=impact_age*2.8;
    let shock=exp(-pow((length(delta)-ring_radius)/.025,2.))*exp(-impact_age*9.);
    return color+vec3(.45,1.6,1.1)*(spark*3.+shock*3.);
}
fn charge_color(p: vec3<f32>, normal: vec3<f32>, view: vec3<f32>) -> vec3<f32> {
    let f=device_frame();let q=((p-u.emitter.xyz)*mat3x3(f.right,f.up,f.forward)-CHAMBER_CENTER)/CHAMBER_HALF;
    let t=u.camera_time.w;let angle=atan2(q.y,q.x);let z=q.z;
    let charge=u.forward_charge.w*u.emitter.w;
    let speed=2.+charge*9.;let swirl=fbm(vec3(q.x*4.+t*.7,q.y*5.-t*.9,q.z*4.));
    // Opposing phase flows meet in white interference crests. Artistic energy effect.
    let positive=pow(max(sin(angle*5.+z*12.-t*speed+swirl*4.),0.),7.)*sqrt(2.*u.network_phase.y);
    let negative=pow(max(sin(angle*7.-z*14.+t*speed*.83-swirl*3.+u.network_phase.z),0.),7.)*sqrt(2.*(1.-u.network_phase.y));
    let conflict=positive*negative;
    let fill_height=-.85+1.7*u.aim_fill.w+.045*sin(angle*4.-t*3.);
    let liquid=1.-smoothstep(fill_height-.06,fill_height+.06,q.y);
    let base=mix(vec3(.012,.027,.035),vec3(.015,.22,.14),liquid);
    let fresnel=.04+.96*pow(1.-max(dot(normal,view),0.),5.);
    let glass=environment_light(reflect(-view,normal))*fresnel;
    return base+glass+(vec3(.05,1.,.8)*positive+vec3(.6,.08,1.)*negative+vec3(2.5,2.,1.5)*conflict)*(.08+charge*3.)*liquid;
}
// Top screen: the device display texture, mip level from its on-screen footprint.
fn screen_color(p: vec3<f32>, d: vec3<f32>, n: vec3<f32>, distance: f32) -> vec3<f32> {
    let f=device_frame();let q=(p-screen_housing(f))*screen_axes(f);
    let uv=clamp(vec2(.5)+vec2(q.x,-q.y)/(2.*SCREEN_HALF),vec2(0.),vec2(1.));
    let pixel_m=distance*2./(u.right_focal.w*u.screen.y*u.resources.z)/max(abs(dot(d,n)),.2);
    let lod=clamp(log2(max(pixel_m/(2.*SCREEN_HALF)*u.device.y,1.)),0.,u.device.z);
    var image=vec3(.004,.010,.014);
    if u.device.x>.5 {image=textureSampleLevel(device_screen,linear_sampler,uv,lod).rgb*1.4;}
    return image+environment_light(reflect(d,n))*(.02+.5*pow(1.-max(dot(-d,n),0.),5.));
}
fn surface_color(o: vec3<f32>, d: vec3<f32>, hit: Hit) -> vec3<f32> {
    if hit.material==0. {return environment_light(d);}
    let p=o+d*hit.distance;let n=hit.normal;let light=normalize(vec3(-.4,.8,-.6));
    let ndl=max(dot(n,light),0.);var base=vec3(.1,.12,.14);
    if hit.material==1. {
        let checker=f32((i32(floor(p.x*2.))+i32(floor(p.z*2.))) & 1);
        let coverage=clamp(1.-max(fwidth(p.x*2.),fwidth(p.z*2.)),0.,1.);
        base=mix(vec3(.085,.1025,.1075),mix(vec3(.055,.07,.075),vec3(.115,.135,.14),checker),coverage);
        let grid=1.-smoothstep(.012,.024,min(abs(fract(p.x*2.)-.5),abs(fract(p.z*2.)-.5)));
        base+=vec3(.012)*grid*coverage;
    } else if hit.material==2. || hit.material==6. {
        let plane=vec2(dot(p-u.wall_center.xyz,u.wall_right.xyz),dot(p-u.wall_center.xyz,u.wall_up.xyz));
        let tile=abs(fract(plane*vec2(2.,1.5))-.5);
        base=vec3(.075,.09,.105)*(.7+.3*noise(p*70.));
        if max(tile.x,tile.y)>.486 {base*=.4;}
    } else if hit.material==3. {base=vec3(.23,.12,.045);}
    else if hit.material==4. {return charge_color(p,n,-d);}
    else if hit.material==8. {return screen_color(p,d,n,hit.distance);}
    else if hit.material==7. {base=vec3(.075,.08,.085);}
    else if hit.material==5. {base=vec3(.13,.16,.17);let edge=pow(1.-max(dot(-d,n),0.),3.);return base*.4+environment_light(reflect(d,n))*.65+vec3(.05,.65,.48)*edge*(.1+u.emitter.w*u.forward_charge.w);}
    var color=base*(.22+.95*ndl);
    let scale=sqrt(max(u.portal.z,0.));let dist=length(p-u.portal_center.xyz);
    let back_wall=(hit.material==2. && dot(d,u.wall_normal.xyz)>=0.) || (hit.material==6. && dot(d,u.exit_normal.xyz)>=0.);
    if !back_wall {color+=base*vec3(.12,1.1,.85)*scale*1.8/(1.+dist*dist*2.5);}
    // An analytic soft contact shadow anchors the fictional device.
    if hit.material==1. {let foot=u.emitter.xyz-u.aim_fill.xyz*.3;let shadow=exp(-dot(p.xz-foot.xz,p.xz-foot.xz)/.10);color*=1.-.4*shadow;}
    let fog=1.-exp(-hit.distance*3.912/max(u.environment.x,.1));
    return mix(color,vec3(.10,.15,.19),fog);
}
fn scene_color(o: vec3<f32>, d: vec3<f32>, hit: Hit) -> vec3<f32> {
    let base=surface_color(o,d,hit);
    let p=o+d*hit.distance;
    // The entry mouth lies on the face the mark hit: wall, ground or a box face.
    let on_entry=(hit.material==1. || hit.material==2. || hit.material==3.) && abs(dot(p-u.portal_center.xyz,u.entry_normal.xyz))<.003;
    if on_entry || (hit.material==6. && u.network_phase.x>.5) {
        return portal_color(p,base,d,hit.material==6.);
    }
    return base;
}
fn sample_scene(o: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let original=scene_hit(o,d);let ray=rift_ray(o,d,original);
    return scene_color(o,ray.direction,ray.hit);
}
fn depth_at(p: vec2<i32>,fallback: f32) -> f32 {
    let bounds=vec2<i32>(textureDimensions(depth_image))-1;let s=textureLoad(depth_image,clamp(p,vec2(0),bounds),0);
    return select(fallback,s.x,s.a>.5);
}
fn normal_at(uv: vec2<f32>,pixel: vec2<i32>,z: f32) -> vec3<f32> {
    let point=world_point(uv,z);
    let l=depth_at(pixel-vec2(1,0),z);let r=depth_at(pixel+vec2(1,0),z);let top=depth_at(pixel-vec2(0,1),z);let bottom=depth_at(pixel+vec2(0,1),z);
    let dx=select(point-world_point(uv-vec2(u.screen.z,0.),l),world_point(uv+vec2(u.screen.z,0.),r)-point,abs(r-z)<abs(l-z));
    let dy=select(point-world_point(uv-vec2(0.,u.screen.w),top),world_point(uv+vec2(0.,u.screen.w),bottom)-point,abs(bottom-z)<abs(top-z));
    var n=normalize(cross(dx,dy));if dot(n,u.camera_time.xyz-point)<0. {n=-n;}return n;
}
fn fresnel(ci: f32,eta: f32) -> f32 {
    let ct=sqrt(max(1.-(1.-ci*ci)/(eta*eta),0.));
    let rs=(ci-eta*ct)/max(ci+eta*ct,.00001);let rp=(eta*ci-ct)/max(eta*ci+ct,.00001);return .5*(rs*rs+rp*rp);
}
fn ggx(n: vec3<f32>,v: vec3<f32>,roughness: f32,ior: f32) -> vec3<f32> {
    let light=normalize(vec3(-.4,.8,-.6));let halfv=normalize(v+light);
    let nv=max(dot(n,v),.0001);let nl=max(dot(n,light),0.);let nh=max(dot(n,halfv),0.);let vh=max(dot(v,halfv),0.);
    let a2=pow(roughness,4.);let denom=nh*nh*(a2-1.)+1.;let distribution=a2/(3.14159265*denom*denom);
    let k=pow(roughness+1.,2.)/8.;let geometry=nv/(nv*(1.-k)+k)*nl/max(nl*(1.-k)+k,.0001);
    let f0=pow((ior-1.)/(ior+1.),2.);let f=f0+(1.-f0)*pow(1.-vh,5.);
    return vec3(4.,4.8,5.2)*min(distribution*geometry*f/(4.*nv),80.);
}
// Condensation cloud of the CO2 that leaves the nozzle behind the dose (visual model).
// Isentropic expansion from the regulator cools the gas well below the dew point, so the
// humid air it entrains fogs. A turbulent puff grows as r=r0(1+t/t0)^(1/4) and drifts
// along the barrel; its optical depth falls with dilution (r0/r)^2 and evaporation.
fn co2_cloud(d: vec3<f32>, scene_distance: f32, color: vec3<f32>) -> vec3<f32> {
    let age=u.environment.w;let r0=u.resources.w;
    if r0<=0. || age<0. || age>1.2 {return color;}
    let growth=pow(1.+age/.012,.25);let r=r0*growth;
    let center=u.emitter.xyz+u.aim_fill.xyz*(r0*(.6+3.*(growth-1.)));
    let along=dot(center-u.camera_time.xyz,d);
    if along<=0. || along>scene_distance {return color;}
    let miss=length(u.camera_time.xyz+d*along-center);
    let depth=2.5/(growth*growth)*exp(-age/.35)*exp(-miss*miss/(r*r));
    let wisps=.65+.7*fbm((u.camera_time.xyz+d*along-center)/r*2.+vec3(0.,age*2.,0.));
    let alpha=1.-exp(-depth*wisps);
    return mix(color,vec3(.82,.86,.9)*(.55+.45*environment_light(vec3(0.,1.,0.))),alpha);
}
@fragment fn composite(in: FullscreenOut) -> @location(0) vec4<f32> {
    let d=world_ray(in.uv);let hit=scene_hit(u.camera_time.xyz,d);
    let bent=rift_ray(u.camera_time.xyz,d,hit);var color=scene_color(u.camera_time.xyz,bent.direction,bent.hit);
    let pixel=vec2<i32>(in.position.xy);let data=textureLoad(depth_image,pixel,0);
    if data.a>.5 && data.x<dot(d,u.forward_charge.xyz)*hit.distance+.0005 {
        let p=world_point(in.uv,data.x);let v=-d;let n=normal_at(in.uv,pixel,data.x);
        let ior=u.material.x;let f=fresnel(clamp(dot(n,v),0.,1.),ior);let refracted=refract(d,n,1./ior);
        let path=textureLoad(thickness_image,pixel,0).x/max(abs(dot(n,refracted)),.2);
        let transmission=exp(-u.absorption.xyz*path);
        var background=sample_scene(p+refracted*.002,refracted);
        // Liquid lying on the solid (film): wet darkening of the diffuse surface below,
        // Lekner and Dorf 1988, a_w=a(1-r_e)(1-r_i)/(1-a r_i), r_i=1-(1-r_e)/n^2.
        // Not where the open mouth replaces the wall: there the view passes through.
        let mouth=p-u.portal_center.xyz;
        let q=vec2(dot(mouth,u.entry_right.xyz),dot(mouth,u.entry_up.xyz))/max(u.portal.xy*sqrt(u.portal.z),vec2(1e-5));
        let through=u.portal.z>.00001 && u.entry_normal.w>.5 && abs(dot(mouth,u.entry_normal.xyz))<.02 && dot(q,q)<1.;
        if !through && dot(d,u.forward_charge.xyz)*hit.distance-data.x<.02 {
            let re=.06;let ri=1.-(1.-re)/(ior*ior);let a=clamp(background,vec3(0.),vec3(1.));
            background=background*(1.-re)*(1.-ri)/(1.-a*ri);
        }
        let reflected=environment_light(reflect(d,n));
        color=f*reflected+(1.-f)*(transmission*background+(1.-transmission)*vec3(.015,.20,.09))+ggx(n,v,u.material.y,ior);
        // Subtle speed-weighted energy inclusions, tied to actual particle velocity/age.
        let excitation=exp(-data.z*9.)*min(data.y/40.,1.);
        color+=vec3(.025,.5,.32)*excitation*u.network_phase.w*(.3+.7*pow(1.-max(dot(n,v),0.),3.));
        if u.material.w>.5 {color=.5+.5*n;}
    }
    color=co2_cloud(d,hit.distance,color);
    return vec4(max(color,vec3(0.)),1.);
}
