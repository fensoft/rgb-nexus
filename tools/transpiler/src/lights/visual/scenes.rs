pub(super) fn lower(
    id: &str,
    state: &mut &'static str,
    _init: &mut String,
) -> Option<&'static str> {
    Some(match id {
        "bd3b544f" => {
            *state = "stars:Vec<[f64;3]>,";
            *_init = "h.seed.set(7);".into();
            r#"
            let spawn=||[(h.random()-0.5)*320.,(h.random()-0.5)*200.,0.2+h.random()*0.8];
            self.stars.resize_with(n("stars").clamp(20.,400.).round() as usize,spawn);
            c.fill_rect(0.,0.,320.,200.,"rgba(0,0,0,0.35)");
            let step=n("speed")/100.*dt;
            let stars=self.stars.iter_mut().filter_map(|s|{
                s[2]-=step;
                if s[2]<=0.02{*s=spawn();}
                let (x,y)=(160.+s[0]/s[2],100.+s[1]/s[2]);
                if !(0. ..320.).contains(&x)||!(0. ..200.).contains(&y){*s=spawn();return None;}
                Some((x,y,((1.-s[2])*3.).max(0.6)))
            });
            c.star_discs(h.text("starColor"),stars);"#
        }
        "260884ff" => {
            r#"
            let count=n("spiralCount");
            c.width=-0.0412*count+7.12;
            let velocity=PI*0.00625*n("speed");
            self.phase+=if h.flag("reverse"){-velocity}else{velocity};
            let sign=if h.flag("mirror"){1.}else{-1.};
            for i in 0..count.ceil() as usize{
                self.phase+=sign*(TAU/count);c.begin();
                for j in 0..100{
                    let radius=j as f64*2.;
                    c.line_to(160.+radius*self.phase.cos(),100.+radius*self.phase.sin());
                    self.phase+=sign*(TAU/100.*(4.-n("zoom")));
                }
                c.stroke(&hsl(i as f64*(360./count),100.,50.));
            }"#
        }
        "6298863b" => {
            r##"
            for (i,col) in ["#ffffff","#ffff00","#00ffff","#00ff00","#ff00ff","#ff0000","#0000ff","#000000"].iter().enumerate(){
                c.fill_rect(i as f64*40.,0.,40.,100.,col);
            }
            for x in 0..320{
                let v=(x as f64*255./319.).round();
                c.fill_rect(x as f64,100.,1.,100.,&rgb(v,v,v));
            }
            if h.flag("marker"){c.fill_rect((h.time/20.%320.).floor(),100.,2.,100.,"red");}"##
        }
        "500b8c10" => {
            r##"
            self.phase+=dt*n("speed")/20.;
            c.op="source-over".into();c.fill_rect(0.,0.,320.,200.,"#02030a");c.op="lighter".into();
            for i in 0..n("curtains").clamp(1.,6.).round() as usize{
                let i=i as f64;
                let hue=(n("hue")+i*35.)%360.;
                let g=linear(0.,0.,0.,200.,&[(0.,&format!("hsla({hue},100%,60%,0)")),(0.45,&format!("hsla({hue},100%,55%,0.55)")),(1.,&format!("hsla({},100%,40%,0)",(hue+40.)%360.))]);
                c.begin();c.move_to(0.,200.);
                for x in (0..=320).step_by(8){
                    let x=x as f64;
                    c.line_to(x,70.+(x*0.02+self.phase*(1.+i*0.3)+i).sin()*30.+(x*0.051-self.phase*0.7).sin()*14.);
                }
                c.line_to(320.,200.);c.close();c.fill(&g);
            }"##
        }
        "2b0f0124" => {
            r#"
            self.phase+=dt*n("speed")*0.06*if h.flag("reverse"){-1.}else{1.};
            let colors:Vec<_>=(0..=6).map(|i|hsl(i as f64*60.,n("saturation").clamp(0.,100.),50.)).collect();
            let stops:Vec<_>=colors.iter().enumerate().map(|(i,s)|(i as f64/6.,s.as_str())).collect();
            // The shim maps three-argument gradients to linear ones with a zero fourth argument.
            c.fill_rect(0.,0.,320.,200.,&linear(self.phase,160.,100.,0.,&stops));"#
        }
        "62cecd05" => {
            r#"
            self.phase=(self.phase+dt*n("speed")*3.6)%360.;
            let dir=h.text("direction");
            let horizontal=matches!(dir,"Right"|"Left");
            let len=if horizontal{320}else{200};
            let span=len as f64*n("spread").max(10.)/100.;
            for i in 0..len{
                let offset=if matches!(dir,"Right"|"Down"){i}else{len-1-i};
                let hue=((offset as f64/span*360.-self.phase)%360.+360.)%360.;
                // JS toFixed(1) rounds exact ties upward, unlike Rust formatting.
                let scaled=hue*10.;
                let hue=if scaled.fract()==0.5 && hue.mul_add(10.,-scaled)>=0.{scaled.ceil()/10.}else{hue};
                let col=format!("hsl({hue:.1},{}%,50%)",n("saturation").clamp(0.,100.));
                if horizontal{c.fill_rect(i as f64,0.,1.,200.,&col);}else{c.fill_rect(0.,i as f64,320.,1.,&col);}
            }"#
        }
        "9fe99546" => {
            *state = "hue:f64,";
            r#"
            let text=match h.text("message"){""=>"Lightloom",v=>v};
            c.fill_rect(0.,0.,320.,200.,h.text("background"));
            self.phase=(self.phase+dt*n("speed")*4.)%(text.encode_utf16().count() as f64*7.+320.);
            let mut x=320.-self.phase;
            let font="bold 150px sans-serif";
            if h.flag("rainbow"){
                self.hue=(self.hue+dt*90.)%360.;
                for (i,ch) in text.chars().enumerate(){
                    c.text(&ch.to_string(),x,100.,&hsl((self.hue+i as f64*40.)%360.,100.,55.),font,"");
                    x+=7.;
                }
            }else{c.text(text,x,100.,h.text("textColor"),font,"");}"#
        }
        "a98581be" => {
            r##"
            let sky=linear(0.,0.,0.,110.,&[(0.,h.text("skyTop")),(1.,h.text("skyBottom"))]);
            c.fill_rect(0.,0.,320.,110.,&sky);
            if h.flag("sun"){
                c.begin();c.arc(160.,110.,55.,PI,0.);
                c.fill(&linear(0.,30.,0.,110.,&[(0.,"#ffe600"),(1.,"#ff0080")]));
                for i in 0..5{c.fill_rect(100.,102.-i as f64*9.,120.,2.+i as f64*0.6,h.text("skyBottom"));}
            }
            c.fill_rect(0.,110.,320.,90.,"#07001a");c.width=1.5;
            for i in -12..=12{c.begin();c.move_to(160.+i as f64*6.,110.);c.line_to(160.+i as f64*60.,200.);c.stroke(h.text("gridColor"));}
            for i in 0..10{
                let y=110.+((i as f64+t%1.)/10.).powf(2.2)*90.;
                c.begin();c.move_to(0.,y);c.line_to(320.,y);c.stroke(h.text("gridColor"));
            }"##
        }
        "f34482bd" => {
            *state = "flies:Vec<[f64;5]>,";
            r#"
            self.flies.resize_with(n("count").round() as usize,||[h.random()*320.,h.random()*200.,h.random()*6.28,h.random()*6.28,h.random()*360.]);
            c.fill_rect(0.,0.,320.,200.,"rgba(0,0,0,0.18)");
            for [x,y,a,p,hue] in &mut self.flies{
                *a+=(h.random()-0.5)*0.3;*p+=n("speed")/600.;
                *x=(*x+a.cos()*n("speed")/40.+320.)%320.;*y=(*y+a.sin()*n("speed")/40.+200.)%200.;
                let b=0.5+0.5*(*p*3.).sin();
                let color=if h.flag("rainbow"){format!("hsla({hue},100%,60%,{b})")}else{h.text("color").into()};
                let g=radial(*x,*y,0.,*x,*y,18.,&[(0.,&color),(1.,"transparent")]);
                c.alpha=b;c.fill_rect(*x-18.,*y-18.,36.,36.,&g);c.alpha=1.;
            }"#
        }
        "7245f689" => {
            *state = "comets:Vec<[f64;5]>,";
            r#"
            let mode=h.text("mode");
            let spawn=||{
                let a=h.random()*PI*2.;
                let hue=match mode{"Eis"=>180.+h.random()*50.,"Feuer"=>h.random()*45.,_=>h.random()*360.};
                [160.-a.cos()*200.,100.-a.sin()*140.,a.cos(),a.sin(),hue]
            };
            self.comets.resize_with(n("count").round() as usize,spawn);
            c.fill_rect(0.,0.,320.,200.,&rgba(0.,0.,0.,0.32-n("trail")*0.028));
            for comet in &mut self.comets{
                comet[0]+=comet[2]*n("speed")*0.4;comet[1]+=comet[3]*n("speed")*0.4;
                let [x,y,_,_,hue]=*comet;
                if !(-60. ..=380.).contains(&x)||!(-60. ..=260.).contains(&y){*comet=spawn();continue;}
                let (a,b)=if mode=="Weiß"{("white".into(),"rgba(255,255,255,0)".into())}else{(hsl(hue,100.,70.),format!("hsla({hue},100%,50%,0)"))};
                c.begin();c.arc(x,y,22.,0.,TAU);c.fill(&radial(x,y,0.,x,y,22.,&[(0.,&a),(1.,&b)]));
            }"#
        }
        _ => return None,
    })
}
