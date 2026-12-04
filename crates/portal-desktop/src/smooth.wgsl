@group(0) @binding(1) var depth_image: texture_2d<f32>;
@fragment fn smooth_depth(in: FullscreenOut) -> @location(0) vec4<f32> {
    let pixel=vec2<i32>(in.position.xy);let bounds=vec2<i32>(textureDimensions(depth_image))-1;
    let center=textureLoad(depth_image,pixel,0);
    if center.a<.5 {return center;}
    var sum=vec4(0.);var weight=0.;let sigma=max(u.material.z*1.2,.0001);
    for(var y=-3;y<=3;y++) {for(var x=-3;x<=3;x++) {
        let sample=textureLoad(depth_image,clamp(pixel+vec2(x,y),vec2(0),bounds),0);
        if sample.a>.5 {let dz=(sample.x-center.x)/sigma;let w=exp(-f32(x*x+y*y)/8.-dz*dz*.5);sum+=sample*w;weight+=w;}
    }}
    return sum/max(weight,.00001);
}
