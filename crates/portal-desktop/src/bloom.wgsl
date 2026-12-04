@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;
@fragment fn bloom(in: FullscreenOut) -> @location(0) vec4<f32> {
    let size=vec2<f32>(textureDimensions(source));
    let extract=size.x>u.screen.x*.75;var sum=vec3(0.);var weight=0.;
    for(var y=-3;y<=3;y++) {for(var x=-3;x<=3;x++) {
        let w=exp(-f32(x*x+y*y)/5.);let uv=in.uv+vec2<f32>(f32(x),f32(y))*2./size;
        var color=textureSampleLevel(source,linear_sampler,uv,0.).rgb;
        if extract {let peak=max(color.r,max(color.g,color.b));color*=max(peak-1.,0.)/max(peak,.0001);}
        sum+=color*w;weight+=w;
    }}
    return vec4(sum/weight,1.);
}
