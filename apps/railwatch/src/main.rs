#![cfg_attr(any(target_os = "none", wp2_sim), no_main, cfg_attr(target_os = "none", no_std))]
#[cfg(not(any(target_os = "none", wp2_sim)))]
fn main() {}
#[cfg(any(target_os = "none", wp2_sim))]
mod device {
    use cmf_wp2_app::{Api, BUTTON, CROWN, PAUSE, RESUME, TOUCH_DOWN};
    use core::fmt::Write;
    cmf_wp2_app::entry!(main);
    cmf_wp2_app::app_icon!();
    const ROUTES: [(&str,&str);10] = [
        ("Odintsovo","Fili"),("Fili","Odintsovo"),("Nakhabino","Tushinskaya"),
        ("Tushinskaya","Nakhabino"),("Podolsk","Tsaritsyno"),("Tsaritsyno","Podolsk"),
        ("Lobnya","Savyolovskaya"),("Savyolovskaya","Lobnya"),("Aprelevka","Kievskaya"),
        ("Kievskaya","Aprelevka")];
    struct Line { b:[u8;64], n:usize }
    impl Line { fn new()->Self { Self{b:[0;64],n:0} } fn text(&self)->&str {core::str::from_utf8(&self.b[..self.n]).unwrap_or("")} }
    impl Write for Line { fn write_str(&mut self,s:&str)->core::fmt::Result {if s.len()>self.b.len()-self.n{return Err(core::fmt::Error)} self.b[self.n..self.n+s.len()].copy_from_slice(s.as_bytes());self.n+=s.len();Ok(())} }
    fn draw(api:&Api,route:usize,tomorrow:bool) {
        api.rect(0,0,api.width,api.height,0);
        let x=api.width as i16/2-110;
        let mut title=Line::new();
        let _=write!(title,"RailWatch {}/10",route+1);
        api.text(x,65,title.text(),0xffff);
        api.text(x,95,ROUTES[route].0,0xffff);
        api.text(x,120,ROUTES[route].1,0xffff);
        api.text(x,150,if tomorrow {"Tomorrow - DEMO"} else {"Today - DEMO"},0xfd20);
        let now=api.time().map(|t| {
            let local=t.hour as i32*60+t.minute as i32;
            let offset=if t.utc_offset_min==i16::MIN {180} else {t.utc_offset_min as i32};
            (local-offset+180).rem_euclid(1440) as u32
        }).unwrap_or(0);
        let first=if tomorrow {360} else {now};
        let step=12;
        let start=first+(step-first%step)%step;
        for i in 0..4 {
            let dep=start+i*step;
            if dep>=1440 {break}
            let arr=(dep+18+route as u32*2)%1440;
            let mut line=Line::new();
            let _=write!(line,"{:02}:{:02} > {:02}:{:02}",dep/60,dep%60,arr/60,arr%60);
            api.text(x,185+i as i16*36,line.text(),if i==0 {0x07e0}else{0xffff});
        }
        api.text(x,345,"Tap: day / Crown: route",0xffff);
        api.show();
    }
    fn main(api:&'static Api)->i32 {
        let mut route=0usize;let mut tomorrow=false;let mut paused=false;
        loop {
            if !paused {draw(api,route,tomorrow);}
            if let Some(e)=api.event(if paused {u32::MAX}else{30_000}) {
                match e.kind {
                    BUTTON=>return 0,
                    PAUSE=>paused=true,
                    RESUME=>paused=false,
                    CROWN if !paused && e.delta>0=>route=(route+1)%10,
                    CROWN if !paused && e.delta<0=>route=(route+9)%10,
                    TOUCH_DOWN if !paused=>tomorrow=!tomorrow,
                    _=>{}
                }
            }
        }
    }
}
