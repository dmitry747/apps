use std::{fs,path::PathBuf};
fn main(){
 let raw=include_str!("Roboto.b64");
 let mut bytes=Vec::new();let mut acc=0u32;let mut bits=0;
 for b in raw.bytes(){let v=match b{b'A'..=b'Z'=>b-b'A',b'a'..=b'z'=>b-b'a'+26,b'0'..=b'9'=>b-b'0'+52,b'+'=>62,b'/'=>63,_=>continue};acc=(acc<<6)|v as u32;bits+=6;if bits>=8{bits-=8;bytes.push((acc>>bits) as u8);}}
 let font=fontdue::Font::from_bytes(bytes,fontdue::FontSettings::default()).unwrap();
 let mut out=String::from("fn glyph(size:u8,ch:char)->(i32,i32,i32,i32,i32,&'static [u8]){match (size,ch){\n");
 for size in [22u8,32,112]{for ch in (' '..='~').chain('А'..='я').chain(['Ё','ё','→']){if size!=22 && !ch.is_ascii_digit() && ch!=':' {continue} if size==22 && !ch.is_ascii_digit() && !"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyzАБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя :>→".contains(ch){continue}let(m,b)=font.rasterize(ch,size as f32);let b:Vec<u8>=b.chunks(2).map(|p| (p[0]&0xf0)|(p.get(1).copied().unwrap_or(0)>>4)).collect();out.push_str(&format!("({}, {:?})=>({},{},{},{},{},&{:?}),\n",size,ch,m.width,m.height,m.xmin,m.ymin,m.advance_width.round() as i32,b));}}
 out.push_str("_=>(0,0,0,0,0,&[])}}");
 fs::write(PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("glyphs.rs"),out).unwrap();
 println!("cargo:rerun-if-changed=Roboto.b64");
}
