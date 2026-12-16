// All authored colors use sRGB values. Only convert on hardware with an sRGB target.
struct Camera {
    projection: mat4x4<f32>,
    inverse: mat4x4<f32>,
    eye_time: vec4f,
    screen: vec4f,
    picked: vec4f,
}
@group(0) @binding(0) var<uniform> scene: Camera;
@group(0) @binding(1) var atlas: texture_2d<f32>;

@group(0) @binding(2) var overlay: texture_2d<f32>;

struct Vertex {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) rel: vec3f,
    @location(2) shade: vec4f,
    @location(3) @interpolate(flat) flags: vec2f,
}
@vertex fn vertex(
    @builtin(vertex_index) index: u32,
    @location(0) center_tile: vec4f,
    @location(1) u: vec3f,
    @location(2) v: vec3f,
    @location(3) light: vec4f,
) -> Vertex {
    let corner = array<u32,6>(0u,1u,2u,2u,1u,3u)[index];
    let uv = vec2f(f32(corner&1u), f32(corner>>1u));
    let tile = center_tile.w;
    let center = center_tile.xyz;
    var p = center + u*(uv.x-0.5) + v*(uv.y-0.5);
    var out: Vertex;
    out.flags = vec2f(tile,0.);
    out.uv = uv;
    out.shade = light;
    if tile < 0. {
        out.clip = vec4f((p.xy / scene.screen.xy - 0.5)*vec2f(2.,-2.),0.,1.);
        out.uv.y = 1.-uv.y;
    } else if tile == 0. {
        out.clip = vec4f(uv*2.-1.,1.,1.);
        let far = scene.inverse * vec4f(out.clip.xy,0.97,1.);
        out.rel = far.xyz / far.w - scene.eye_time.xyz;
    } else {
        let time = scene.eye_time.w;
        if tile == 12. || tile == 21. || tile == 24. {
            p.x += uv.y * 0.12 * sin(time*2.8-center.x*0.8+center.z*0.15);
        }
        if tile == 23. { p.x += sin(time*0.021) * 18.; }
        let block = center - cross(u,v)*0.5;
        if distance(block,scene.picked.xyz) < 0.05 { out.flags.y = 1.; }
        out.shade = vec4f(light[corner]);
        out.rel = p - scene.eye_time.xyz;
        out.clip = scene.projection * vec4f(p,1.);
    }
    return out;
}

fn color(c:vec3f) -> vec3f {
    let rgb = clamp(c,vec3f(0.),vec3f(1.));
    if scene.screen.z > 0.5 { return pow(rgb, vec3f(2.2)); }
    return rgb;
}
fn sky(ray:vec3f) -> vec3f {
    let y = ray.y;
    let sunset = vec3f(0.95,0.949,0.858);
    let cyan = vec3f(0.455,0.812,0.983);
    let base = mix(mix(sunset,cyan,smoothstep(-0.17,0.118,y)),
        vec3f(0.075,0.415,0.868), smoothstep(0.025,0.52,y));
    let below = mix(base,vec3f(0.42,0.77,0.93), smoothstep(0.18,0.78,-y));
    let sun = distance(ray,normalize(vec3f(0.035,0.167,-1.)));
    let haze = mix(below,vec3f(1.,0.91,0.68), 0.61*exp(-sun*6.));
    return mix(haze,vec3f(1.,1.,0.87),1.-smoothstep(0.055,0.059,sun));
}
@fragment fn fragment(in:Vertex)->@location(0) vec4f {
    let tile = i32(in.flags.x);
    if tile == 0 { return vec4f(color(sky(normalize(in.rel))),1.); }
    if tile == -1 { return vec4f(color(in.shade.rgb),in.shade.w); }
    if tile == -100 {
        let px = vec2i(vec2f(in.uv.x,1.-in.uv.y)*vec2f(textureDimensions(overlay)));
        let sample = textureLoad(overlay,px,0);
        return vec4f(color(sample.rgb / max(sample.a,0.001)),sample.a);
    }
    var uv = in.uv;
    if tile == 8 { uv.y = fract(uv.y + scene.eye_time.w * 0.52); }
    let pixel = clamp(vec2i(uv*16.),vec2i(0),vec2i(15));
    let row = select(tile, -tile-1, tile<0);
    let paint = textureLoad(atlas,pixel+vec2i(0,16*row),0);
    if paint.a < 0.5 { discard; }
    if tile < 0 { return vec4f(color(paint.rgb),1.); }
    let d = length(in.rel);
    let light = in.shade.r;
    var rgb = paint.rgb*light + vec3f(0.018,0.055,0.175)*max(0.,1.-light);
    if tile == 23 {
        rgb = mix(vec3f(0.64,0.81,0.92),vec3f(1.,0.993,0.928),smoothstep(0.89,1.,light));
        rgb = mix(rgb,sky(normalize(in.rel)),0.12+0.35*smoothstep(82.,145.,d));
    } else {
        rgb = mix(rgb, vec3f(0.77,0.875,1.),smoothstep(12.,95.,d)*0.74);
        if scene.screen.w>0.5 {
            let mist = smoothstep(34.,53.,d) * (1.-smoothstep(0.41,0.61,in.clip.x/scene.screen.x));
            rgb = mix(rgb, vec3f(0.875,0.947,0.981),mist*0.9);
        }
        if tile == 8 { rgb += vec3f(0.054,0.082,0.09); }
    }
    if in.flags.y>0.5 {
        let edge = max(abs(uv.x-0.5),abs(uv.y-0.5));
        rgb = mix(rgb,vec3f(1.,0.97,0.68),select(0.11,0.97,edge>0.477));
    }
    if scene.picked.w>0.5 { rgb = mix(rgb,vec3f(0.05,0.58,0.69),0.4); }
    return vec4f(color(rgb),1.);
}
