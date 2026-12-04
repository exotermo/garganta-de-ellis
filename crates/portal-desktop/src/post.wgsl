@group(0) @binding(1) var hdr_image: texture_2d<f32>;
@group(0) @binding(2) var bloom_image: texture_2d<f32>;
@group(0) @binding(3) var overlay_image: texture_2d<f32>;
@group(0) @binding(4) var linear_sampler: sampler;
@fragment fn post(in: FullscreenOut) -> @location(0) vec4<f32> {
    var color=textureSampleLevel(hdr_image,linear_sampler,in.uv,0.).rgb+textureSampleLevel(bloom_image,linear_sampler,in.uv,0.).rgb*.28;
    let edge=in.uv*(1.-in.uv);color*=.78+.22*pow(clamp(edge.x*edge.y*16.,0.,1.),.3);
    color=color/(1.+color);
    // HUD is decoded from sRGB by its texture; output target performs the single encode.
    let pixel=clamp(vec2<i32>(in.uv*u.screen.xy),vec2(0),vec2<i32>(u.screen.xy)-1);
    let hud=textureLoad(overlay_image,pixel,0);return vec4(mix(color,hud.rgb,hud.a),1.);
}
