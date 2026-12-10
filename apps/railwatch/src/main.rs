#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]
#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}
#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use cmf_wp2_app::{Api,BUTTON,CROWN,PAUSE,RESUME,TOUCH_UP};
    use cmf_wp2_ui::{Surface,font,color::Rgb,draw::rrect};
    use core::fmt::Write;
    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    const ROUTES:[(&str,&str);10]=[("Odintsovo","Fili"),("Fili","Odintsovo"),("Nakhabino","Tushinskaya"),("Tushinskaya","Nakhabino"),("Podolsk","Tsaritsyno"),("Tsaritsyno","Podolsk"),("Lobnya","Savyolovskaya"),("Savyolovskaya","Lobnya"),("Aprelevka","Kievskaya"),("Kievskaya","Aprelevka")];
    const GREEN:u16=0x6734; const WHITE:u16=0xffff; const GREY:u16=0x9cf3;
    struct Line { b:[u8;64], n:usize }
    impl Line { fn new()->Self { Self{b:[0;64],n:0} } fn text(&self)->&str {core::str::from_utf8(&self.b[..self.n]).unwrap_or("")} }
    impl Write for Line { fn write_str(&mut self,s:&str)->core::fmt::Result {if s.len()>self.b.len()-self.n{return Err(core::fmt::Error)} self.b[self.n..self.n+s.len()].copy_from_slice(s.as_bytes());self.n+=s.len();Ok(())} }
    fn label(s:&mut impl Surface,x:i32,y:i32,t:&str,c:u16){font::draw(s,x-font::width(t)/2,y,t,c);}
    fn pill(s:&mut impl Surface,x:i32,y:i32,w:i32,h:i32,c:u16){rrect(s,x,y,w,h,h/2,Rgb::from565(c),Rgb::from565(0));}
    fn time(n:u32)->Line{let mut l=Line::new();let _=write!(l,"{:02}:{:02}",n/60%24,n%60);l}
    fn digit(s:&mut impl Surface,x:i32,y:i32,n:u32){
        const MASK:[u8;10]=[63,6,91,79,102,109,125,7,127,111];
        let seg=[(10,0,42,10),(52,10,10,38),(52,58,10,38),(10,96,42,10),(0,58,10,38),(0,10,10,38),(10,48,42,10)];
        for (i,(dx,dy,w,h)) in seg.iter().copied().enumerate(){if MASK[n as usize]&(1<<i)!=0{rrect(s,x+dx,y+dy,w,h,4,Rgb::from565(GREEN),Rgb::from565(0));}}
    }
    fn draw(api:&Api,route:usize,details:bool,tomorrow:bool){
        let mut s=api;
        s.rect(0,0,466,466,0);
        let (a,b)=ROUTES[route];
        let (line,col)=match route{0|1|6|7=>("D1",0xfda5),2..=5=>("D2",0xf24f),_=>("Rail",0x35d3)};
        pill(&mut s,203,43,60,30,col);label(&mut s,233,49,line,0);
        let mut title=Line::new();let _=write!(title,"{} > {}",a,b);
        label(&mut s,233,83,title.text(),WHITE);
        let now=api.time().and_then(|t|if t.utc_offset_min==i16::MIN{None}else{Some((t.hour as i32*60+t.minute as i32-t.utc_offset_min as i32+180).rem_euclid(1440) as u32)});
        let Some(now)=now else{label(&mut s,233,190,"Sync watch time",WHITE);label(&mut s,233,230,"DEMO",GREY);api.show();return};
        let start=if tomorrow{360}else{now.max(360)};
        let dep=start+(12-start%12)%12;
        if details {
            label(&mut s,233,115,if tomorrow{"Tomorrow"}else{"Today"},GREY);
            for i in 0..4{let d=dep+i*12;if d>=1440{break}let y=148+i as i32*48; if i==0{pill(&mut s,75,y-5,316,42,0x19e8);}
                label(&mut s,151,y,time(d).text(),if i==0{GREEN}else{WHITE});
                label(&mut s,233,y,">",GREY);
                label(&mut s,315,y,time(d+18+route as u32*2).text(),WHITE);}
            label(&mut s,233,355,"Tap top: day",GREY);
            label(&mut s,233,383,"Tap bottom: back",GREY);
        } else {
            if dep>=1440 {label(&mut s,233,185,"No more trains",WHITE);}
            else {
                let left=dep-now;
                if left<100{digit(&mut s,162,122,left/10);digit(&mut s,242,122,left%10);}else{let mut l=Line::new();let _=write!(l,"{} min",left);label(&mut s,233,170,l.text(),GREEN);}
                label(&mut s,233,240,"Minutes to departure",GREEN);
                label(&mut s,145,280,time(dep).text(),WHITE);label(&mut s,233,280,">",GREY);label(&mut s,321,280,time(dep+18+route as u32*2).text(),WHITE);
                label(&mut s,145,307,"Departure",GREY);label(&mut s,321,307,"Arrival",GREY);
                if dep+12<1440{pill(&mut s,88,340,290,38,0x2104);let mut l=Line::new();let _=write!(l,"Next: {}",time(dep+12).text());label(&mut s,233,349,l.text(),WHITE);}
            }
        }
        for i in 0..10{pill(&mut s,164+i*15,405,9,9,if i as usize==route{GREEN}else{0x4208});}
        label(&mut s,233,424,"DEMO",0xfd20);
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
