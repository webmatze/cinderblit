//! Deferred 2D renderer. Everything is drawn at a low internal resolution and scaled up
//! by an integer factor; the internal size adapts to the window so it is always filled.
use crate::canvas::{Canvas, Rgb};
use crate::font;
use glow::HasContext;
use std::collections::HashMap;

pub const FLAT: f32 = -1.0e6;
const ATLAS: i32 = 2048;
const MAX_LIGHTS: usize = 48;
/// How far a shadow ray is followed, in px of crossed tiles.
const SHADOW_REACH: f32 = 416.0;

/// A region in the atlas. `ox/oy` is the anchor in pixels.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sprite {
    pub u: f32,
    pub v: f32,
    pub w: f32,
    pub h: f32,
    pub ox: f32,
    pub oy: f32,
}

/// One sprite draw.
#[derive(Clone, Copy, Debug)]
pub struct Spr {
    pub s: Sprite,
    pub x: f32,
    pub y: f32,
    pub flip: bool,
    pub rot: f32,
    pub sx: f32,
    pub sy: f32,
    pub col: [f32; 4],
    /// world y of the ground contact for standing sprites, `FLAT` for floor pixels
    pub ground: f32,
    pub flash: f32,
    pub emis: f32,
}
impl Spr {
    pub fn new(s: Sprite, x: f32, y: f32) -> Self {
        Spr { s, x, y, flip: false, rot: 0.0, sx: 1.0, sy: 1.0, col: [1.0; 4], ground: FLAT, flash: 0.0, emis: 0.0 }
    }
    pub fn stand(mut self, y: f32) -> Self {
        self.ground = y;
        self
    }
    pub fn flip(mut self, f: bool) -> Self {
        self.flip = f;
        self
    }
    pub fn rot(mut self, r: f32) -> Self {
        self.rot = r;
        self
    }
    pub fn scale(mut self, x: f32, y: f32) -> Self {
        self.sx = x;
        self.sy = y;
        self
    }
    pub fn a(mut self, a: f32) -> Self {
        self.col[3] = a;
        self
    }
    pub fn col(mut self, c: [f32; 3]) -> Self {
        self.col = [c[0], c[1], c[2], self.col[3]];
        self
    }
    pub fn flash(mut self, f: f32) -> Self {
        self.flash = f;
        self
    }
    pub fn emis(mut self, e: f32) -> Self {
        self.emis = e;
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub r: f32,
    pub col: [f32; 3],
    pub shadow: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trans {
    None,
    /// the view travels in direction (dx,dy): old frame leaves on the opposite side
    Slide(f32, f32, f32),
    /// circle around a screen point, t: 1 open .. 0 closed; negative t shows the old frame
    Iris(f32, f32, f32),
    /// swirl and dissolve from the old frame
    Swirl(f32),
}

/// Full-screen look settings for a frame.
#[derive(Clone, Debug)]
pub struct Post {
    pub ambient: [f32; 3],
    pub bloom: f32,
    pub vignette: f32,
    pub aberration: f32,
    pub tint: [f32; 3],
    pub desat: f32,
    pub crt: bool,
    pub waves: Vec<[f32; 4]>, // x, y, radius, strength (internal px)
    pub heat: f32,
    pub time: f32,
    pub trans: Trans,
}
impl Default for Post {
    fn default() -> Self {
        Post {
            ambient: [0.4; 3], bloom: 0.8, vignette: 0.4, aberration: 0.0, tint: [1.0; 3], desat: 0.0,
            crt: false, waves: vec![], heat: 0.0, time: 0.0, trans: Trans::None,
        }
    }
}

type V = [f32; 12];

struct Target {
    fbo: glow::Framebuffer,
    tex: Vec<glow::Texture>,
    w: i32,
    h: i32,
}

pub struct AtlasBuilder {
    items: Vec<(String, Canvas, f32, f32)>,
}
impl AtlasBuilder {
    pub fn new() -> Self {
        let mut white = Canvas::new(4, 4);
        white.rect(0, 0, 4, 4, [255; 3]);
        AtlasBuilder { items: vec![("white".into(), white, 0.0, 0.0)] }
    }
    pub fn add(&mut self, name: impl Into<String>, c: Canvas, ox: f32, oy: f32) {
        self.items.push((name.into(), c, ox, oy));
    }
    pub fn get(&self, name: &str) -> Option<&Canvas> {
        self.items.iter().find(|i| i.0 == name).map(|i| &i.1)
    }
    /// Contact sheet of every sprite whose name starts with one of `pre`, scaled up. For looking at art.
    pub fn sheet(&self, path: &str, pre: &[&str], k: i32, width: i32, bg: Rgb) {
        let its: Vec<_> = self.items.iter().filter(|i| pre.iter().any(|p| i.0.starts_with(p))).collect();
        let (mut x, mut y, mut row, mut pos) = (2, 2, 0, vec![]);
        for i in &its {
            if x + i.1.w + 2 > width {
                x = 2;
                y += row + 3;
                row = 0;
            }
            pos.push((x, y));
            x += i.1.w + 3;
            row = row.max(i.1.h);
        }
        let mut out = Canvas::new(width, y + row + 2);
        out.rect(0, 0, out.w, out.h, bg);
        for (i, p) in its.iter().zip(pos) {
            for yy in 0..i.1.h {
                for xx in 0..i.1.w {
                    let q = i.1.px[(yy * i.1.w + xx) as usize];
                    if q[3] > 0 {
                        out.set(p.0 + xx, p.1 + yy, crate::canvas::mix(bg, [q[0], q[1], q[2]], q[3] as f32 / 255.0));
                    }
                }
            }
        }
        let o = out.scale(k);
        let b: Vec<u8> = o.px.iter().flatten().copied().collect();
        let _ = crate::canvas::save_png(path, o.w as u32, o.h as u32, &b);
    }
    /// Anchor at bottom centre, for standing things.
    pub fn stand(&mut self, name: impl Into<String>, c: Canvas) {
        let (w, h) = (c.w as f32, c.h as f32);
        self.add(name, c, (w / 2.0).floor(), h);
    }
    pub fn center(&mut self, name: impl Into<String>, c: Canvas) {
        let (w, h) = (c.w as f32, c.h as f32);
        self.add(name, c, (w / 2.0).floor(), (h / 2.0).floor());
    }
}
impl Default for AtlasBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Renderer {
    gl: glow::Context,
    p_sprite: glow::Program,
    p_flat: glow::Program,
    p_light: glow::Program,
    p_bright: glow::Program,
    p_blur: glow::Program,
    p_final: glow::Program,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    quad: glow::VertexArray,
    atlas: [glow::Texture; 2],
    pub sprites: HashMap<String, Sprite>,
    glyphs: HashMap<char, Sprite>,
    white: Sprite,
    pub atlas_rgba: Vec<u8>,
    gbuf: Option<Target>,
    lit: Option<Target>,
    prev: Option<Target>,
    ui_t: Option<Target>,
    /// Stands in for the window when that is hidden: its own pixels may never exist.
    out: Option<Target>,
    hidden: bool,
    bloom: Vec<[Target; 2]>,
    occ: glow::Texture,
    occ_info: [f32; 4],
    /// side of an occluder tile in px
    occ_tile: f32,
    world: Vec<(f32, Spr)>,
    glow_l: Vec<Spr>,
    over: Vec<Spr>,
    ui: Vec<Spr>,
    pub lights: Vec<Light>,
    pub post: Post,
    /// camera top-left in world px
    pub cam: (f32, f32),
    pub vw: i32,
    pub vh: i32,
    pub scale: i32,
    win: (i32, i32),
    min_view: (i32, i32),
    verts: Vec<V>,
}

const VS: &str = "#version 330 core
layout(location=0) in vec2 p; layout(location=1) in vec2 t; layout(location=2) in vec4 c; layout(location=3) in vec4 m;
uniform vec2 res; uniform vec2 cam; out vec2 uv; out vec4 col; out vec4 mi; out float wy;
void main(){ uv=t/2048.0; col=c; mi=m; wy=p.y; vec2 q=(p-cam)/res*2.0-1.0; gl_Position=vec4(q.x,-q.y,0,1); }";

const FS_SPRITE: &str = "#version 330 core
in vec2 uv; in vec4 col; in vec4 mi; in float wy; uniform sampler2D a; uniform sampler2D n;
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2;
void main(){
  vec4 t=texture(a,uv); float al=t.a*col.a; if(al<0.01) discard;
  vec4 s=texture(n,uv);
  vec2 xy=(s.rg*255.0-128.0)/127.0; xy.x*=mi.w; float z=sqrt(max(0.0,1.0-dot(xy,xy)));
  vec3 w; float h=0.0;
  if(mi.x>-9.0e5){ h=max(0.0,mi.x-wy); w=normalize(vec3(xy.x, z*0.75-xy.y*0.35, xy.y*0.7+z*0.45+0.05)); }
  else w=vec3(xy.x,-xy.y,z);
  float e=max(s.b,mi.z);
  o0=vec4(mix(t.rgb*col.rgb,vec3(1.0),mi.y),al);
  float k=step(0.99,al);
  o1=vec4(w.xy*0.5+0.5,max(e,mi.y),k);
  o2=vec4(h/96.0,0.0,0.0,k);
}";

const FS_FLAT: &str = "#version 330 core
in vec2 uv; in vec4 col; in vec4 mi; in float wy; uniform sampler2D a; out vec4 o; uniform float add;
void main(){ vec4 t=texture(a,uv); if(t.a*col.a<0.004) discard; vec3 c=mix(t.rgb,vec3(1.0),mi.y)*col.rgb;
  o=add>0.5?vec4(c*t.a*col.a,0.0):vec4(c,t.a*col.a); }";

const VS_FULL: &str = "#version 330 core
out vec2 uv; void main(){ vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2); uv=p; gl_Position=vec4(p*2.0-1.0,0,1); }";

const FS_LIGHT: &str = "#version 330 core
in vec2 uv; out vec4 o; uniform sampler2D g0,g1,g2,occ; uniform vec2 cam,res; uniform vec3 ambient; uniform vec4 oi; uniform float tile; uniform int steps;
uniform int nl; uniform vec4 lp[48]; uniform vec4 lc[48];
const float B[16]=float[16](0.,8.,2.,10.,12.,4.,14.,6.,3.,11.,1.,9.,15.,7.,13.,5.);
bool solid(ivec2 c){ if(c.x<0||c.y<0||c.x>=int(oi.x)||c.y>=int(oi.y)) return false; return texelFetch(occ,c,0).r>0.5; }
float trace(vec2 a, vec2 b){ // 1 = visible
  a=(a-oi.zw)/tile; b=(b-oi.zw)/tile; ivec2 c=ivec2(floor(a)), e=ivec2(floor(b)), s0=c; vec2 d=b-a;
  vec2 st=sign(d); vec2 inv=1.0/max(abs(d),vec2(1e-5)); vec2 tm=(st*(floor(a)-a)+st*0.5+0.5)*inv; bool in0=solid(c);
  for(int i=0;i<steps;i++){ if(c==e) return 1.0;
    if(tm.x<tm.y){ c.x+=int(st.x); if(tm.x>1.0) return 1.0; tm.x+=inv.x; } else { c.y+=int(st.y); if(tm.y>1.0) return 1.0; tm.y+=inv.y; }
    bool so=solid(c); if(so&&c!=e){ if(!in0) return 0.0; } else in0=false; }
  return 1.0; }
void main(){
  ivec2 ip=ivec2(gl_FragCoord.xy); vec4 a=texelFetch(g0,ip,0); vec4 b=texelFetch(g1,ip,0); float h=texelFetch(g2,ip,0).r*96.0;
  vec2 sp=vec2(gl_FragCoord.x,res.y-gl_FragCoord.y); vec2 wp=sp+cam; vec3 P=vec3(wp.x,wp.y+h,h);
  vec2 nxy=b.xy*2.0-1.0; vec3 N=vec3(nxy,sqrt(max(0.0,1.0-dot(nxy,nxy))));
  vec3 L=ambient*(0.78+0.22*N.z);
  for(int i=0;i<nl;i++){ vec3 d=lp[i].xyz-P; float r=lp[i].w; float ds=length(d*vec3(1.0,1.12,0.8)); if(ds>=r) continue;
    float q=1.0-(ds*ds)/(r*r); float at=q*q; float nd=max(dot(N,normalize(d)),0.0); float w=at*(0.32+0.85*nd);
    if(lc[i].a>0.5){ vec2 g=P.xy; vec2 lpv=lp[i].xy; vec2 pr=normalize(vec2(-(lpv.y-g.y),lpv.x-g.x)+1e-4)*3.5;
      float v=(trace(g,lpv)+trace(g,lpv+pr)+trace(g,lpv-pr))/3.0; w*=mix(0.12,1.0,v); }
    L+=lc[i].rgb*w; }
  float lm=max(L.r,max(L.g,L.b)); int bi=(ip.y&3)*4+(ip.x&3); float bands=14.0;
  float ql=floor(lm*bands+(B[bi]+0.5)/16.0)/bands; L*=mix(1.0,ql/max(lm,1e-4),0.75);
  vec3 c=a.rgb*mix(L,vec3(1.0),0.0); c=mix(c,a.rgb*max(vec3(1.15),L*0.6),b.z);
  o=vec4(c,b.z);
}";

const FS_BRIGHT: &str = "#version 330 core
in vec2 uv; out vec4 o; uniform sampler2D t; void main(){ vec4 c=texture(t,uv); float m=max(c.r,max(c.g,c.b));
  float k=smoothstep(0.75,1.35,m); o=vec4(c.rgb*max(k,c.a*0.65),1.0); }";

const FS_BLUR: &str = "#version 330 core
in vec2 uv; out vec4 o; uniform sampler2D t; uniform vec2 d;
void main(){ vec3 c=texture(t,uv).rgb*0.227; c+=(texture(t,uv+d*1.385).rgb+texture(t,uv-d*1.385).rgb)*0.316; c+=(texture(t,uv+d*3.231).rgb+texture(t,uv-d*3.231).rgb)*0.0703; o=vec4(c,1.0); }";

const FS_FINAL: &str = "#version 330 core
out vec4 o; uniform sampler2D lit,ui,b0,b1,b2,prev; uniform vec2 res,win; uniform float scale,bloom,vig,ab,desat,crt,time,heat;
uniform vec3 tint; uniform vec4 waves[6]; uniform int nw; uniform vec4 tr; uniform vec2 tc;
vec3 scene(vec2 ip){ // internal px, y down
  vec2 u=(floor(ip)+0.5)/res; u.y=1.0-u.y; vec3 c;
  if(ab>0.01){ vec2 dx=vec2(ab/res.x,0); c=vec3(texture(lit,u+dx).r,texture(lit,u).g,texture(lit,u-dx).b); } else c=texture(lit,u).rgb;
  vec2 s=ip/res; s.y=1.0-s.y; c+=(texture(b0,s).rgb*0.35+texture(b1,s).rgb*0.45+texture(b2,s).rgb*0.55)*bloom; return c; }
vec3 old(vec2 ip){ vec2 u=(floor(ip)+0.5)/res; u.y=1.0-u.y; return texture(prev,u).rgb; }
void main(){
  vec2 sp=vec2(gl_FragCoord.x,win.y-gl_FragCoord.y)/scale; vec2 ip=sp;
  for(int i=0;i<nw;i++){ vec2 d=ip-waves[i].xy; float l=length(d); float k=l-waves[i].z; if(abs(k)<14.0){ ip+=normalize(d+1e-3)*cos(k/14.0*1.57)*waves[i].w; } }
  if(heat>0.0) ip.x+=round(sin(ip.y*0.22+time*3.1)*heat*smoothstep(0.2,1.0,ip.y/res.y));
  vec3 c; int m=int(tr.x+0.5); float t=tr.y;
  if(m==1){ vec2 off=tr.zw*res; vec2 a=ip+off*t; vec2 b=ip-off*(1.0-t);
    bool inold=all(greaterThanEqual(a,vec2(0)))&&all(lessThan(a,res)); c=inold?old(a):scene(b); }
  else if(m==3){ vec2 ctr=res*0.5; vec2 d=ip-ctr; float l=length(d)/res.x; float an=(1.0-abs(2.0*t-1.0))*5.0*max(0.0,1.0-l*1.4); mat2 R=mat2(cos(an),sin(an),-sin(an),cos(an));
    vec2 q=ctr+R*d; q=clamp(q,vec2(0),res-1.0); float n=fract(sin(dot(floor(ip),vec2(12.99,78.2)))*43758.5); c=(n+0.001<smoothstep(0.35,0.65,t))?scene(q):old(q); c+=vec3(0.45,0.25,0.8)*(1.0-abs(2.0*t-1.0))*0.5; }
  else if(m==2&&t<0.0) c=old(ip); else c=scene(ip);
  c*=tint; float g=dot(c,vec3(0.3,0.59,0.11)); c=mix(c,vec3(g),desat);
  c=mix(c,vec3(1.0)-exp(-c*1.0),smoothstep(vec3(0.85),vec3(2.5),c)*0.6);
  vec2 v=sp/res-0.5; c*=1.0-vig*smoothstep(0.25,0.85,length(v*vec2(1.0,0.9)));
  if(m==2){ float l=length(floor(sp)-tc); float R=t*t*length(res)*0.8; c*=step(l,R); if(l<R&&l>R-2.0&&t<0.98) c+=vec3(0.5,0.4,0.25); }
  vec2 u=(floor(sp)+0.5)/res; u.y=1.0-u.y; vec4 w=texture(ui,u); c=c*(1.0-w.a)+w.rgb;
  if(crt>0.5){ vec2 f=fract(sp); c*=0.86+0.22*smoothstep(0.0,0.35,f.y)*smoothstep(1.0,0.65,f.y); vec2 q=gl_FragCoord.xy/win-0.5; c*=1.0-dot(q,q)*0.25; }
  o=vec4(c,1.0);
}";

fn program(gl: &glow::Context, vs: &str, fs: &str) -> glow::Program {
    unsafe {
        let p = gl.create_program().unwrap();
        for (t, s) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
            let sh = gl.create_shader(t).unwrap();
            gl.shader_source(sh, s);
            gl.compile_shader(sh);
            if !gl.get_shader_compile_status(sh) {
                panic!("shader: {}\n{}", gl.get_shader_info_log(sh), s);
            }
            gl.attach_shader(p, sh);
        }
        gl.link_program(p);
        if !gl.get_program_link_status(p) {
            panic!("link: {}", gl.get_program_info_log(p));
        }
        p
    }
}

fn texture(gl: &glow::Context, ifmt: u32, w: i32, h: i32, fmt: u32, ty: u32, data: Option<&[u8]>, linear: bool) -> glow::Texture {
    unsafe {
        let t = gl.create_texture().unwrap();
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.tex_image_2d(glow::TEXTURE_2D, 0, ifmt as i32, w, h, 0, fmt, ty, glow::PixelUnpackData::Slice(data));
        let f = if linear { glow::LINEAR } else { glow::NEAREST } as i32;
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, f);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, f);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE as i32);
        t
    }
}

fn target(gl: &glow::Context, w: i32, h: i32, fmts: &[(u32, u32)], linear: bool) -> Target {
    unsafe {
        let fbo = gl.create_framebuffer().unwrap();
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        let mut tex = vec![];
        let mut bufs = vec![];
        for (i, (f, ty)) in fmts.iter().enumerate() {
            let t = texture(gl, *f, w, h, glow::RGBA, *ty, None, linear);
            let at = glow::COLOR_ATTACHMENT0 + i as u32;
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, at, glow::TEXTURE_2D, Some(t), 0);
            bufs.push(at);
            tex.push(t);
        }
        gl.draw_buffers(&bufs);
        assert_eq!(gl.check_framebuffer_status(glow::FRAMEBUFFER), glow::FRAMEBUFFER_COMPLETE);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        Target { fbo, tex, w, h }
    }
}

fn free(gl: &glow::Context, t: Option<Target>) {
    if let Some(t) = t {
        unsafe {
            gl.delete_framebuffer(t.fbo);
            for x in t.tex {
                gl.delete_texture(x);
            }
        }
    }
}

impl Renderer {
    pub fn new(gl: glow::Context, atlas: AtlasBuilder, min_view: (i32, i32), hidden: bool) -> Self {
        unsafe {
            let p_sprite = program(&gl, VS, FS_SPRITE);
            let p_flat = program(&gl, VS, FS_FLAT);
            let p_light = program(&gl, VS_FULL, FS_LIGHT);
            let p_bright = program(&gl, VS_FULL, FS_BRIGHT);
            let p_blur = program(&gl, VS_FULL, FS_BLUR);
            let p_final = program(&gl, VS_FULL, FS_FINAL);
            let vao = gl.create_vertex_array().unwrap();
            let vbo = gl.create_buffer().unwrap();
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            for (i, n, o) in [(0, 2, 0), (1, 2, 2), (2, 4, 4), (3, 4, 8)] {
                gl.enable_vertex_attrib_array(i);
                gl.vertex_attrib_pointer_f32(i, n, glow::FLOAT, false, 48, o * 4);
            }
            let quad = gl.create_vertex_array().unwrap();
            // pack atlas
            let (rgba, nrm, sprites, glyphs) = pack(atlas);
            let ta = texture(&gl, glow::RGBA8, ATLAS, ATLAS, glow::RGBA, glow::UNSIGNED_BYTE, Some(&rgba), false);
            let tn = texture(&gl, glow::RGBA8, ATLAS, ATLAS, glow::RGBA, glow::UNSIGNED_BYTE, Some(&nrm), false);
            let occ = texture(&gl, glow::R8, 1, 1, glow::RED, glow::UNSIGNED_BYTE, Some(&[0]), false);
            let white = sprites["white"];
            Renderer {
                gl, p_sprite, p_flat, p_light, p_bright, p_blur, p_final, vao, vbo, quad, atlas: [ta, tn],
                sprites, glyphs, white, atlas_rgba: rgba, gbuf: None, lit: None, prev: None, ui_t: None, out: None, hidden, bloom: vec![],
                occ, occ_info: [0.0; 4], occ_tile: 16.0, world: vec![], glow_l: vec![], over: vec![], ui: vec![], lights: vec![],
                post: Post::default(), cam: (0.0, 0.0), vw: 0, vh: 0, scale: 1, win: (0, 0), min_view, verts: vec![],
            }
        }
    }

    pub fn dump_atlas(&self, path: &str) {
        let _ = crate::canvas::save_png(path, ATLAS as u32, ATLAS as u32, &self.atlas_rgba);
    }

    /// Look up a sprite; missing names give a loud magenta-free fallback and a log line.
    pub fn spr(&self, name: &str) -> Sprite {
        match self.sprites.get(name) {
            Some(s) => *s,
            None => {
                eprintln!("missing sprite: {name}");
                self.white
            }
        }
    }
    pub fn has(&self, name: &str) -> bool {
        self.sprites.contains_key(name)
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        let (w, h) = (w.max(1), h.max(1));
        if self.win == (w, h) {
            return;
        }
        self.win = (w, h);
        if self.hidden {
            free(&self.gl, self.out.take());
            self.out = Some(target(&self.gl, w, h, &[(glow::RGBA8, glow::UNSIGNED_BYTE)], false));
        }
        self.scale = (w / self.min_view.0).min(h / self.min_view.1).max(1);
        let (vw, vh) = ((w + self.scale - 1) / self.scale, (h + self.scale - 1) / self.scale);
        if (vw, vh) == (self.vw, self.vh) {
            return;
        }
        self.vw = vw;
        self.vh = vh;
        let gl = &self.gl;
        for t in [self.gbuf.take(), self.lit.take(), self.prev.take(), self.ui_t.take()] {
            free(gl, t);
        }
        for [a, b] in self.bloom.drain(..) {
            free(gl, Some(a));
            free(gl, Some(b));
        }
        let u8f = (glow::RGBA8, glow::UNSIGNED_BYTE);
        let f16 = (glow::RGBA16F, glow::HALF_FLOAT);
        self.gbuf = Some(target(gl, vw, vh, &[u8f, u8f, u8f], false));
        self.lit = Some(target(gl, vw, vh, &[f16], false));
        self.prev = Some(target(gl, vw, vh, &[f16], false));
        self.ui_t = Some(target(gl, vw, vh, &[u8f], false));
        for k in [2, 4, 8] {
            let (bw, bh) = ((vw / k).max(1), (vh / k).max(1));
            self.bloom.push([target(gl, bw, bh, &[f16], true), target(gl, bw, bh, &[f16], true)]);
        }
    }

    /// Tiles that cast shadows: `w` x `h` cells of `tile` px each, 0 = open, 255 = blocks light.
    /// `ox,oy` = world px of the grid origin.
    pub fn occluders(&mut self, w: i32, h: i32, data: &[u8], tile: f32, ox: f32, oy: f32) {
        assert!(tile >= 1.0, "occluder tiles of {tile} px");
        assert_eq!(data.len(), (w * h) as usize, "occluder grid is not {w}x{h}");
        unsafe {
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.occ));
            self.gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            self.gl.tex_image_2d(glow::TEXTURE_2D, 0, glow::R8 as i32, w, h, 0, glow::RED, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(data)));
        }
        self.occ_info = [w as f32, h as f32, ox, oy];
        self.occ_tile = tile;
    }

    pub fn world(&mut self, key: f32, s: Spr) {
        self.world.push((key, s));
    }
    /// Additive, unlit.
    pub fn glow(&mut self, s: Spr) {
        self.glow_l.push(s);
    }
    /// Alpha blended in world space after lighting.
    pub fn over(&mut self, s: Spr) {
        self.over.push(s);
    }
    pub fn ui(&mut self, s: Spr) {
        self.ui.push(s);
    }
    pub fn px(&self, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) -> Spr {
        let mut s = self.white;
        s.u += 1.0;
        s.v += 1.0;
        s.w = 2.0;
        s.h = 2.0;
        let f = |v: u8| v as f32 / 255.0;
        Spr::new(s, x, y).scale(w / 2.0, h / 2.0).col([f(c[0]), f(c[1]), f(c[2])]).a(a)
    }
    pub fn ui_rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb, a: f32) {
        let s = self.px(x, y, w, h, c, a);
        self.ui.push(s);
    }
    pub fn light(&mut self, x: f32, y: f32, z: f32, r: f32, col: [f32; 3], k: f32, shadow: bool) {
        self.lights.push(Light { x, y, z, r, col: [col[0] * k, col[1] * k, col[2] * k], shadow });
    }

    pub fn text_w(&self, s: &str) -> f32 {
        let mut w = 0.0;
        for c in s.chars() {
            w += self.glyphs.get(&c).map_or(3.0, |g| g.w + 1.0);
        }
        (w - 1.0f32).max(0.0)
    }
    fn text_sprs(&self, s: &str, x: f32, y: f32, c: Rgb, a: f32, k: f32) -> Vec<Spr> {
        let f = |v: u8| v as f32 / 255.0;
        let mut cx = x;
        let mut out = vec![];
        for ch in s.chars() {
            if let Some(g) = self.glyphs.get(&ch) {
                out.push(Spr::new(*g, cx, y).scale(k, k).col([f(c[0]), f(c[1]), f(c[2])]).a(a));
                cx += (g.w + 1.0) * k;
            } else {
                cx += 3.0 * k;
            }
        }
        out
    }
    /// UI text with a 1px drop shadow. `al`: 0 left, 0.5 centre, 1 right.
    pub fn text(&mut self, s: &str, x: f32, y: f32, c: Rgb, a: f32, al: f32) {
        self.text_k(s, x, y, c, a, al, 1.0)
    }
    pub fn text_k(&mut self, s: &str, x: f32, y: f32, c: Rgb, a: f32, al: f32, k: f32) {
        let x = (x - self.text_w(s) * k * al).round();
        let y = y.round();
        let sh = self.text_sprs(s, x + k, y + k, [12, 10, 20], a * 0.85, k);
        self.ui.extend(sh);
        let t = self.text_sprs(s, x, y, c, a, k);
        self.ui.extend(t);
    }
    /// UI text without a shadow.
    pub fn ui_raw(&mut self, s: &str, x: f32, y: f32, c: Rgb, a: f32) {
        let t = self.text_sprs(s, x.round(), y.round(), c, a, 1.0);
        self.ui.extend(t);
    }
    /// World-space label drawn after lighting.
    pub fn label(&mut self, s: &str, x: f32, y: f32, c: Rgb, a: f32) {
        let x = (x - self.text_w(s) * 0.5).round();
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0)] {
            let t = self.text_sprs(s, x + dx, y.round() + dy, [12, 10, 20], a, 1.0);
            self.over.extend(t);
        }
        let t = self.text_sprs(s, x, y.round(), c, a, 1.0);
        self.over.extend(t);
    }
    /// Greedy word wrap.
    pub fn wrap(&self, s: &str, w: f32) -> Vec<String> {
        let mut out = vec![];
        for para in s.split('\n') {
            let mut line = String::new();
            for word in para.split(' ') {
                let t = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
                if self.text_w(&t) > w && !line.is_empty() {
                    out.push(std::mem::take(&mut line));
                    line = word.to_string();
                } else {
                    line = t;
                }
            }
            out.push(line);
        }
        out
    }

    /// Keep the current lit frame for a transition.
    pub fn snapshot(&mut self) {
        if let (Some(l), Some(p)) = (&self.lit, &self.prev) {
            unsafe {
                let gl = &self.gl;
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(l.fbo));
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(p.fbo));
                gl.blit_framebuffer(0, 0, l.w, l.h, 0, 0, p.w, p.h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
            }
        }
    }

    fn emit(verts: &mut Vec<V>, s: &Spr) {
        let (w, h) = (s.s.w * s.sx, s.s.h * s.sy);
        let ox = if s.flip { s.s.w - s.s.ox } else { s.s.ox } * s.sx;
        let oy = s.s.oy * s.sy;
        let (sn, cs) = if s.rot != 0.0 { s.rot.sin_cos() } else { (0.0, 1.0) };
        let p = |dx: f32, dy: f32| {
            let (a, b) = (dx - ox, dy - oy);
            if s.rot != 0.0 { [s.x + a * cs - b * sn, s.y + a * sn + b * cs] } else { [s.x + a, s.y + b] }
        };
        let (u0, u1) = if s.flip { (s.s.u + s.s.w, s.s.u) } else { (s.s.u, s.s.u + s.s.w) };
        let (v0, v1) = (s.s.v, s.s.v + s.s.h);
        let nf = if s.flip { -1.0 } else { 1.0 };
        let mk = |q: [f32; 2], u: f32, v: f32| -> V {
            [q[0], q[1], u, v, s.col[0], s.col[1], s.col[2], s.col[3], s.ground, s.flash, s.emis, nf]
        };
        let (a, b, c, d) = (mk(p(0.0, 0.0), u0, v0), mk(p(w, 0.0), u1, v0), mk(p(w, h), u1, v1), mk(p(0.0, h), u0, v1));
        verts.extend_from_slice(&[a, b, c, a, c, d]);
    }

    fn draw(&self, p: glow::Program, cam: (f32, f32), add: Option<f32>) {
        if self.verts.is_empty() {
            return;
        }
        unsafe {
            let gl = &self.gl;
            gl.use_program(Some(p));
            gl.uniform_2_f32(gl.get_uniform_location(p, "res").as_ref(), self.vw as f32, self.vh as f32);
            gl.uniform_2_f32(gl.get_uniform_location(p, "cam").as_ref(), cam.0, cam.1);
            self.bind(p, "a", 0, self.atlas[0]);
            if let Some(a) = add {
                gl.uniform_1_f32(gl.get_uniform_location(p, "add").as_ref(), a);
            } else {
                self.bind(p, "n", 1, self.atlas[1]);
            }
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.vbo));
            let bytes = std::slice::from_raw_parts(self.verts.as_ptr() as *const u8, self.verts.len() * 48);
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STREAM_DRAW);
            gl.draw_arrays(glow::TRIANGLES, 0, self.verts.len() as i32);
        }
    }
    fn bind(&self, p: glow::Program, n: &str, unit: u32, t: glow::Texture) {
        unsafe {
            self.gl.active_texture(glow::TEXTURE0 + unit);
            self.gl.bind_texture(glow::TEXTURE_2D, Some(t));
            self.gl.uniform_1_i32(self.gl.get_uniform_location(p, n).as_ref(), unit as i32);
            self.gl.active_texture(glow::TEXTURE0);
        }
    }
    fn full(&self) {
        unsafe {
            self.gl.bind_vertex_array(Some(self.quad));
            self.gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }

    /// Render everything queued this frame to the window.
    pub fn flush(&mut self) {
        let mut verts = std::mem::take(&mut self.verts);
        let cam = (self.cam.0.floor(), self.cam.1.floor());
        let (gb, lit, uit) = (self.gbuf.as_ref().unwrap(), self.lit.as_ref().unwrap(), self.ui_t.as_ref().unwrap());
        unsafe {
            let gl = &self.gl;
            gl.viewport(0, 0, self.vw, self.vh);
            gl.enable(glow::BLEND);
            gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            // world -> g-buffer
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(gb.fbo));
            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            self.world.sort_by(|a, b| a.0.total_cmp(&b.0));
            verts.clear();
            for (_, s) in &self.world {
                Self::emit(&mut verts, s);
            }
        }
        self.verts = std::mem::take(&mut verts);
        self.draw(self.p_sprite, cam, None);
        unsafe {
            let gl = &self.gl;
            // lighting
            gl.disable(glow::BLEND);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(lit.fbo));
            let p = self.p_light;
            gl.use_program(Some(p));
            for (i, n) in ["g0", "g1", "g2"].iter().enumerate() {
                self.bind(p, n, i as u32, gb.tex[i]);
            }
            self.bind(p, "occ", 3, self.occ);
            let u = |n: &str| gl.get_uniform_location(p, n);
            gl.uniform_2_f32(u("cam").as_ref(), cam.0, cam.1);
            gl.uniform_2_f32(u("res").as_ref(), self.vw as f32, self.vh as f32);
            let a = self.post.ambient;
            gl.uniform_3_f32(u("ambient").as_ref(), a[0], a[1], a[2]);
            gl.uniform_4_f32_slice(u("oi").as_ref(), &self.occ_info);
            gl.uniform_1_f32(u("tile").as_ref(), self.occ_tile);
            gl.uniform_1_i32(u("steps").as_ref(), (SHADOW_REACH / self.occ_tile).ceil() as i32);
            // keep the strongest lights when there are too many
            if self.lights.len() > MAX_LIGHTS {
                self.lights.sort_by(|a, b| (b.r * (b.col[0] + b.col[1] + b.col[2])).total_cmp(&(a.r * (a.col[0] + a.col[1] + a.col[2]))));
                self.lights.truncate(MAX_LIGHTS);
            }
            let mut lp = vec![];
            let mut lc = vec![];
            for l in &self.lights {
                lp.extend_from_slice(&[l.x, l.y, l.z, l.r]);
                lc.extend_from_slice(&[l.col[0], l.col[1], l.col[2], l.shadow as i32 as f32]);
            }
            gl.uniform_1_i32(u("nl").as_ref(), self.lights.len() as i32);
            if !lp.is_empty() {
                gl.uniform_4_f32_slice(u("lp").as_ref(), &lp);
                gl.uniform_4_f32_slice(u("lc").as_ref(), &lc);
            }
            self.full();
            gl.enable(glow::BLEND);
        }
        // additive + overlay in world space
        for add in [true, false] {
            let l = if add { std::mem::take(&mut self.glow_l) } else { std::mem::take(&mut self.over) };
            self.verts.clear();
            for s in &l {
                Self::emit(&mut self.verts, s);
            }
            unsafe {
                if add {
                    self.gl.blend_func(glow::ONE, glow::ONE);
                } else {
                    self.gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE);
                }
            }
            self.draw(self.p_flat, cam, Some(if add { 1.0 } else { 0.0 }));
        }
        // ui
        let l = std::mem::take(&mut self.ui);
        self.verts.clear();
        for s in &l {
            Self::emit(&mut self.verts, s);
        }
        unsafe {
            let gl = &self.gl;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(uit.fbo));
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        }
        self.draw(self.p_flat, (0.0, 0.0), Some(0.0));
        unsafe {
            let gl = &self.gl;
            gl.disable(glow::BLEND);
            // bloom chain
            let mut src = lit.tex[0];
            for (i, [a, b]) in self.bloom.iter().enumerate() {
                gl.viewport(0, 0, a.w, a.h);
                let p = if i == 0 { self.p_bright } else { self.p_blur };
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(a.fbo));
                gl.use_program(Some(p));
                self.bind(p, "t", 0, src);
                if i > 0 {
                    gl.uniform_2_f32(gl.get_uniform_location(p, "d").as_ref(), 0.0, 0.0);
                }
                self.full();
                let p = self.p_blur;
                gl.use_program(Some(p));
                let d = gl.get_uniform_location(p, "d");
                for _ in 0..2 {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(b.fbo));
                    self.bind(p, "t", 0, a.tex[0]);
                    gl.uniform_2_f32(d.as_ref(), 1.0 / a.w as f32, 0.0);
                    self.full();
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(a.fbo));
                    self.bind(p, "t", 0, b.tex[0]);
                    gl.uniform_2_f32(d.as_ref(), 0.0, 1.0 / a.h as f32);
                    self.full();
                }
                src = a.tex[0];
            }
            // final composite
            gl.bind_framebuffer(glow::FRAMEBUFFER, self.out.as_ref().map(|t| t.fbo));
            gl.viewport(0, 0, self.win.0, self.win.1);
            let p = self.p_final;
            gl.use_program(Some(p));
            self.bind(p, "lit", 0, lit.tex[0]);
            self.bind(p, "ui", 1, uit.tex[0]);
            for i in 0..3 {
                self.bind(p, ["b0", "b1", "b2"][i], 2 + i as u32, self.bloom[i][0].tex[0]);
            }
            self.bind(p, "prev", 5, self.prev.as_ref().unwrap().tex[0]);
            let u = |n: &str| gl.get_uniform_location(p, n);
            let po = &self.post;
            gl.uniform_2_f32(u("res").as_ref(), self.vw as f32, self.vh as f32);
            gl.uniform_2_f32(u("win").as_ref(), self.win.0 as f32, self.win.1 as f32);
            for (n, v) in [("scale", self.scale as f32), ("bloom", po.bloom), ("vig", po.vignette), ("ab", po.aberration), ("desat", po.desat), ("crt", po.crt as i32 as f32), ("time", po.time), ("heat", po.heat)] {
                gl.uniform_1_f32(u(n).as_ref(), v);
            }
            gl.uniform_3_f32(u("tint").as_ref(), po.tint[0], po.tint[1], po.tint[2]);
            let n = po.waves.len().min(6);
            gl.uniform_1_i32(u("nw").as_ref(), n as i32);
            if n > 0 {
                let f: Vec<f32> = po.waves.iter().take(6).flatten().copied().collect();
                gl.uniform_4_f32_slice(u("waves").as_ref(), &f);
            }
            let (tr, tc) = match po.trans {
                Trans::None => ([0.0; 4], [0.0; 2]),
                Trans::Slide(t, x, y) => ([1.0, t, x, y], [0.0; 2]),
                Trans::Iris(t, x, y) => ([2.0, t, 0.0, 0.0], [x, y]),
                Trans::Swirl(t) => ([3.0, t, 0.0, 0.0], [0.0; 2]),
            };
            gl.uniform_4_f32_slice(u("tr").as_ref(), &tr);
            gl.uniform_2_f32(u("tc").as_ref(), tc[0], tc[1]);
            self.full();
        }
        self.discard();
    }

    /// Drop everything queued (used when a frame is not shown).
    pub fn discard(&mut self) {
        self.world.clear();
        self.glow_l.clear();
        self.over.clear();
        self.ui.clear();
        self.lights.clear();
        self.verts.clear();
        self.post.waves.clear();
    }

    pub fn capture(&self, path: &str) {
        let (w, h) = self.win;
        let mut buf = vec![0u8; (w * h * 4) as usize];
        unsafe {
            self.gl.bind_framebuffer(glow::FRAMEBUFFER, self.out.as_ref().map(|t| t.fbo));
            self.gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
            self.gl.read_pixels(0, 0, w, h, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelPackData::Slice(Some(&mut buf)));
        }
        let row = (w * 4) as usize;
        let mut out = Vec::with_capacity(buf.len());
        for y in (0..h as usize).rev() {
            out.extend_from_slice(&buf[y * row..(y + 1) * row]);
        }
        for p in out.chunks_exact_mut(4) {
            p[3] = 255;
        }
        if let Err(e) = crate::canvas::save_png(path, w as u32, h as u32, &out) {
            eprintln!("screenshot {path}: {e}");
        }
    }
}

type Packed = (Vec<u8>, Vec<u8>, HashMap<String, Sprite>, HashMap<char, Sprite>);

fn pack(b: AtlasBuilder) -> Packed {
    let n = (ATLAS * ATLAS * 4) as usize;
    let (mut rgba, mut nrm) = (vec![0u8; n], vec![0u8; n]);
    let mut items = b.items;
    for (c, g) in font::glyphs() {
        items.push((format!("\u{1}{c}"), g, 0.0, 0.0));
    }
    items.sort_by_key(|i| -i.1.h);
    let (mut x, mut y, mut rh) = (1, 1, 0);
    let mut sprites = HashMap::new();
    let mut glyphs = HashMap::new();
    for (name, c, ox, oy) in items {
        if x + c.w + 1 > ATLAS {
            x = 1;
            y += rh + 1;
            rh = 0;
        }
        assert!(y + c.h + 1 <= ATLAS, "atlas full");
        rh = rh.max(c.h);
        for cy in 0..c.h {
            for cx in 0..c.w {
                let s = (cy * c.w + cx) as usize;
                let d = (((y + cy) * ATLAS + x + cx) * 4) as usize;
                rgba[d..d + 4].copy_from_slice(&c.px[s]);
                let nn = c.normal(cx, cy);
                nrm[d..d + 4].copy_from_slice(&[nn[0], nn[1], c.glow[s], 255]);
            }
        }
        let s = Sprite { u: x as f32, v: y as f32, w: c.w as f32, h: c.h as f32, ox, oy };
        x += c.w + 1;
        if let Some(ch) = name.strip_prefix('\u{1}') {
            glyphs.insert(ch.chars().next().unwrap(), s);
        } else {
            sprites.insert(name, s);
        }
    }
    (rgba, nrm, sprites, glyphs)
}
