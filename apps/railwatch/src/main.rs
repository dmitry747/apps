#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]
#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}
#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use cmf_wp2_app::{Api,BUTTON,CROWN,PAUSE,RESUME,TOUCH_UP};
    use cmf_wp2_ui::{Surface,color::Rgb,draw::rrect};
    use core::fmt::Write;
    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    const ROUTES:[(&str,&str);10]=[("Одинцово","Фили"),("Фили","Одинцово"),("Нахабино","Тушинская"),("Тушинская","Нахабино"),("Подольск","Царицыно"),("Царицыно","Подольск"),("Лобня","Савёловская"),("Савёловская","Лобня"),("Апрелевка","Киевская"),("Киевская","Апрелевка")];
    const GREEN:u16=0x672f; const WHITE:u16=0xffff; const GREY:u16=0x9cf3;
    struct Line { b:[u8;64], n:usize }
    impl Line { fn new()->Self { Self{b:[0;64],n:0} } fn text(&self)->&str {core::str::from_utf8(&self.b[..self.n]).unwrap_or("")} }
    impl Write for Line { fn write_str(&mut self,s:&str)->core::fmt::Result {if s.len()>self.b.len()-self.n{return Err(core::fmt::Error)} self.b[self.n..self.n+s.len()].copy_from_slice(s.as_bytes());self.n+=s.len();Ok(())} }
    include!(concat!(env!("OUT_DIR"), "/glyphs.rs"));
    fn blend(bg:u16,fg:u16,a:u8)->u16{let a=a as u32;let mix=|b:u16,f:u16|->u16{((b as u32*(255-a)+f as u32*a+127)/255) as u16};(mix(bg>>11,fg>>11)<<11)|(mix((bg>>5)&63,(fg>>5)&63)<<5)|mix(bg&31,fg&31)}
    fn text(s:&mut impl Surface,x:i32,y:i32,t:&str,size:u8,c:u16,bg:u16){
        let width:i32=t.chars().map(|ch|glyph(size,ch).4).sum();let mut pos=x-width/2;
        for ch in t.chars(){let(w,h,dx,dy,advance,bitmap)=glyph(size,ch);let top=y+size as i32*4/5-h-dy;
            for j in 0..h{let mut i=0;while i<w{let alpha=|k:i32|{let k=k as usize;let b=bitmap[k/2];(if k%2==0{b>>4}else{b&15})*17};let a=alpha(j*w+i);let mut end=i+1;while end<w&&alpha(j*w+end)==a{end+=1}if a!=0{s.rect(pos+dx+i,top+j,end-i,1,blend(bg,c,a));}i=end;}}pos+=advance;}
    }
    fn label(s:&mut impl Surface,x:i32,y:i32,t:&str,c:u16){text(s,x,y,t,22,c,0);}
    fn ru(s:&mut impl Surface,x:i32,y:i32,t:&str,c:u16){text(s,x,y,t,22,c,0);}
    fn pill(s:&mut impl Surface,x:i32,y:i32,w:i32,h:i32,c:u16){rrect(s,x,y,w,h,h/2,Rgb::from565(c),Rgb::from565(0));}
    fn time(n:u32)->Line{let mut l=Line::new();let _=write!(l,"{:02}:{:02}",n/60%24,n%60);l}
    fn arc(s:&mut impl Surface){for y in 140i32..240 {let dy=y-233;for x in 40i32..426 {if x>85&&x<381{continue}let d=(x-233)*(x-233)+dy*dy;if d>=185*185&&d<=190*190{s.rect(x,y,1,1,0x2104);}}}}
    fn draw(api:&Api,route:usize,details:bool,tomorrow:bool){
        let mut s=api;
        s.rect(0,0,466,466,0);
        let (a,b)=ROUTES[route];
        let (line,col)=match route{0|1|6|7=>("D1",0xfda5),2..=5=>("D2",0xf24f),_=>("ЖД",0x35d3)};
        pill(&mut s,209,48,48,30,col);text(&mut s,233,51,line,22,0,col);
        let mut title=Line::new();let _=write!(title,"{} > {}",a,b);
        ru(&mut s,233,100,title.text(),WHITE);
        let now=api.time().and_then(|t|if t.utc_offset_min==i16::MIN{None}else{Some((t.hour as i32*60+t.minute as i32-t.utc_offset_min as i32+180).rem_euclid(1440) as u32)});
        let Some(now)=now else{ru(&mut s,233,190,"Настройте время",WHITE);ru(&mut s,233,230,"Демо",GREY);api.show();return};
        let start=if tomorrow{360}else{now.max(360)};
        let dep=start+(12-start%12)%12;
        if details {
            ru(&mut s,233,125,if tomorrow{"Завтра"}else{"Сегодня"},GREY);
            for i in 0..4{let d=dep+i*12;if d>=1440{break}let y=148+i as i32*48; if i==0{pill(&mut s,75,y-5,316,42,0x19e8);}
                text(&mut s,151,y,time(d).text(),22,if i==0{GREEN}else{WHITE},if i==0{0x19e8}else{0});
                text(&mut s,233,y,"→",22,GREY,if i==0{0x19e8}else{0});
                text(&mut s,315,y,time(d+18+route as u32*2).text(),22,WHITE,if i==0{0x19e8}else{0});}
            ru(&mut s,233,355,"Сверху: день",GREY);
            ru(&mut s,233,383,"Снизу: назад",GREY);
        } else {
            if dep>=1440 {ru(&mut s,233,185,"Поездов нет",WHITE);}
            else {
                arc(&mut s);let left=dep-now;
                let mut l=Line::new();let _=write!(l,"{:02}",left);text(&mut s,233,116,l.text(),112,GREEN,0);
                ru(&mut s,233,240,"Мин до отправления",GREEN);
                text(&mut s,145,272,time(dep).text(),32,WHITE,0);label(&mut s,233,280,">",GREY);text(&mut s,321,272,time(dep+18+route as u32*2).text(),32,WHITE,0);
                ru(&mut s,145,307,"Отправление",GREY);ru(&mut s,321,307,"Прибытие",GREY);
                if dep+12<1440{pill(&mut s,88,340,290,38,0x1082);let mut l=Line::new();let _=write!(l,"Далее: {}",time(dep+12).text());text(&mut s,233,346,l.text(),22,WHITE,0x1082);}
            }
        }
        for i in 0..10{pill(&mut s,164+i*15,405,9,9,if i as usize==route{GREEN}else{0x4208});}
        ru(&mut s,233,424,"Демо",0xfd20);
        api.show();
    }
    fn main(api:&'static Api)->i32{
        let(mut route,mut details,mut tomorrow,mut paused)=(0usize,false,false,false);
        loop{if !paused{draw(api,route,details,tomorrow);}
            if let Some(e)=api.event(if paused{u32::MAX}else{15_000}){match e.kind{
                BUTTON=>return 0,PAUSE=>paused=true,RESUME=>paused=false,
                CROWN if !paused&&e.delta>0=>route=(route+1)%10,
                CROWN if !paused&&e.delta<0=>route=(route+9)%10,
                TOUCH_UP if !paused=>{if !details{details=true;tomorrow=false;}else if e.y<230{tomorrow=!tomorrow;}else{details=false;tomorrow=false;}},
                _=>{}
            }}
        }
    }
}
