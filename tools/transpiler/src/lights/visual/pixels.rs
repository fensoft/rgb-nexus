pub(super) fn lower(id: &str, prefix: &mut String) -> Option<&'static str> {
    if matches!(id, "81ba4481" | "ee56701a") {
        *prefix += r#"
        fn wheel(hue:f64,sat:f64)->[u8;3]{
            [0.,8.,4.].map(|n|{
                let k=(n+hue/30.)%12.;
                byte((0.5-sat*0.5*(k-3.).min(9.-k).clamp(-1.,1.))*255.)
            })
        }"#;
    }
    let body = match id {
        "050d0ccf" | "0edc3af7" => {
            r#"
            let size=n("scale").floor().max(1.);
            for &[x,y] in h.points{
                let u=(x as f64/size).floor()/10.;
                let v=(y as f64/size).floor()/10.;
                let sample=|s|noise(s,u,v,t/10.);
                let style=if HUE{
                    let a=sample(20);
                    hsl((a*(a*360.)+n("hueOffset"))%360.,n("saturation"),n("brightness"))
                }else{rgb(sample(20).powi(2)*n("rMultiply"),sample(80).powi(2)*n("gMultiply"),sample(60).powi(2)*n("bMultiply"))};
                c.fill_rect(x.into(),y.into(),1.,1.,&style);
            }
            self.phase+=n("speed")/if HUE{10.}else{5.};"#
        }
        "a080e623" => {
            r#"
            self.phase+=elapsed*n("speed")*0.15*if h.flag("reverse"){-1.}else{1.};
            let t=self.phase;
            let pal=palette(h.text("palette"));
            let s=11.-n("scale");
            for &[x,y] in h.points{
                if x>=80||y>=50{continue;}
                let (u,v)=(x as f64/80.*s,y as f64/50.*s);
                let w=(u*1.3+t).sin()+(v*1.7-t*0.8).sin()+((u+v)*0.9+t*1.3).sin();
                let p=((w+3.)/6.).clamp(0.,1.)*2.;
                let i=usize::from(p>=1.);
                c.put(x.into(),y.into(),[0,1,2].map(|k|{
                    let a=pal[i][k]as f64;
                    byte(a+(pal[i+1][k]as f64-a)*(p-i as f64))
                }));
            }"#
        }
        "92429551" => {
            r#"
            self.phase+=dt*n("speed")/15.;
            let k=0.06*60./n("scale").max(10.);
            let mut lut=[[0;3];256];
            for (i,p) in lut.iter_mut().enumerate(){
                let a=i as f64/256.*PI*2.;
                *p=match h.text("palette"){
                    "Ocean"=>[0.,128.+127.*a.sin(),160.+95.*a.cos()],
                    "Lava"=>[200.+55.*a.sin(),80.+80.*(a*2.).sin(),0.],
                    _=>[128.+127.*a.sin(),128.+127.*(a+2.094).sin(),128.+127.*(a+4.189).sin()]
                }.map(|v|v as u8);
            }
            // The shim sparsifies x/y, but the original write cursor advances
            // linearly. Preserve its packed indexing at the sampling boundary.
            for &[x,y] in h.points{
                let color=h.points.get(y as usize*320+x as usize).map(|&[u,v]|{
                    let (u,v)=(u as f64,v as f64);
                    let t=self.phase;
                    let r=((u-160.).powi(2)+(v-100.).powi(2)).sqrt();
                    let value=(u*k+t).sin()+((v*k+t)*0.7).sin()+((u+v)*k*0.5+t*1.3).sin()+(r*k-t).sin();
                    lut[((value+4.)*32.)as usize&255]
                }).unwrap_or_default();
                c.put(x.into(),y.into(),color);
            }"#
        }
        "81ba4481" => {
            r#"
            for &[x,y] in h.points{
                let (u,v)=(x as f64-n("cx"),y as f64-n("cy"));
                let angle=v.atan2(u)*180./PI;
                let hue=((angle+u.hypot(v)*n("twist")/20.+t)%360.+360.)%360.;
                c.put(x.into(),y.into(),wheel(hue,1.));
            }"#
        }
        "ee56701a" => {
            r#"
            for &[x,y] in h.points{
                let (x,y)=(x as f64,y as f64);
                let p=match h.text("direction"){
                    "Left"=>-x,"Up"=>-y,"Down"=>y,"Diagonal"=>(x+y)*0.75,
                    "Radial"=>(x-160.).hypot(y-100.),_=>x,
                };
                let hue=(((p-t)/n("width")*360.)%360.+360.)%360.;
                c.put(x,y,wheel(hue,n("saturation")/100.));
            }"#
        }
        "c9ae501d" => {
            r#"
            let (a,b)=(hex(h.text("colorA")),hex(h.text("colorB")));
            let s=n("scale")/1000.;
            for &[x,y] in h.points{
                let (x,y)=(x as f64,y as f64);
                let v=((x*s*3.+t*3.).sin()+(y*s*4.+t*2.).sin()+((x+y)*s*2.+t).sin()+((x-160.).hypot(y-100.)*s*4.-t*4.).sin())/4.;
                c.put(x,y,[0,1,2].map(|i|byte(a[i]+(b[i]-a[i])*(0.5+0.5*v))));
            }"#
        }
        "18d21acb" => {
            r#"
            let b=[64,128,192][(h.time/4000.).floor() as usize%3];
            for &[x,y] in h.points{
                let (x,y)=(x as f64,y as f64);
                c.put(x,y,[(x*255./319.).round() as u8,(y*255./199.).round() as u8,b]);
            }"#
        }
        "e2bb5897" => {
            r#"
            let (a,b,g)=(hex(h.text("colorA")),hex(h.text("colorB")),hex(h.text("bg")));
            let blobs:Vec<_>=(0..n("blobs").round() as usize).map(|i|{
                let i=i as f64;
                (40.+(t*(0.7+i*0.13)+i*2.1).sin()*80.*0.38,25.+(t*(0.5+i*0.17)+i*1.3).cos()*50.*0.42,6.+(i%3.)*3.)
            }).collect();
            for &[x,y] in h.points{
                if x>=80||y>=50{continue;}let offset=y as usize*80+x as usize;
                if offset>=4000{continue;}
                let (u,v)=((offset%80) as f64,(offset/80) as f64);
                let value:f64=blobs.iter().map(|&(cx,cy,r)|r*r/((u-cx).powi(2)+(v-cy).powi(2)+1.)).sum();
                let inside=((value-0.8)*2.5).clamp(0.,1.);
                let glow=(value*0.6).min(1.);
                c.put(u,v,[0,1,2].map(|i|byte(g[i]*(1.-glow)+(a[i]*inside+b[i]*(1.-inside))*glow)));
            }"#
        }
        _ => return None,
    };
    *prefix += "\nconst DENSE:bool=true;\n";
    Some(body)
}
