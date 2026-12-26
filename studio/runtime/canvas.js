// Private QuickJS compatibility environment. No network, filesystem or module loader.
(()=>{
const G=globalThis, listeners={}, raf=new Map(), timers=new Map()
let serial=0,now=0
G.tapEffects=true;G.h=0;G.s=1;G.v=0
G.Image=class{set src(data){if(typeof data==="string"&&data.startsWith("data:image/png;base64,")){this.idn=n++;__image(this.idn,data.slice(22));this.onload?.()}}}
G.window=G;G.self=G;G.performance={now:()=>now};G.innerWidth=320;G.innerHeight=200;G.devicePixelRatio=1
G.console={clear(){},log(){},warn(){},info(){},error(){},debug(){},time(){},timeEnd(){}}
G.requestAnimationFrame=f=>{raf.set(++serial,f);return serial}
G.cancelAnimationFrame=i=>raf.delete(i)
G.setTimeout=(f,delay=0,...args)=>{timers.set(++serial,[now+delay,0,f,args]);return serial}
G.setInterval=(f,d=16,...args)=>{timers.set(++serial,[now+d,d||1,f,args]);return serial}
G.clearInterval=G.clearTimeout=i=>timers.delete(i)
G.addEventListener=(n,f)=>(listeners[n]??=[]).push(f)
G.removeEventListener=()=>{}
let audioData={freq:Array(200).fill(0),level:-100,density:0}, notifyAudio=G.__audioRead
delete G.__audioRead
G.engine={get audio(){if(notifyAudio){notifyAudio();notifyAudio=null}return audioData},set audio(v){audioData=v},getSensorValue:()=>({value:0,available:false}),sensors:[]}
G.navigator={userAgent:'RGB Hub'}
class Gradient {
 constructor(args){this.args=args;this.stops=[]}
 addColorStop(t,c){if(isFinite(t))this.stops.push([Math.min(1,Math.max(0,+t)),String(c)])}
}
const style=c=>c instanceof Gradient?JSON.stringify(c):String(c)
class ImageData{
 constructor(w,h){this.width=w;this.height=h;this.data=new Uint8ClampedArray(w*h*4)}
}
G.ImageData=ImageData
class Context{
 constructor(canvas){this.canvas=canvas;this.fillStyle=this.strokeStyle='#000';this.globalAlpha=1;this.lineWidth=1;this.globalCompositeOperation='source-over';this.stack=[];this.resetTransform();this.beginPath()}
 save(){this.stack.push([this.fillStyle,this.strokeStyle,this.globalAlpha,this.lineWidth,this.globalCompositeOperation,this.m])}
 restore(){if(this.stack.length)[this.fillStyle,this.strokeStyle,this.globalAlpha,this.lineWidth,this.globalCompositeOperation,this.m]=this.stack.pop()}
 resetTransform(){this.m=[1,0,0,1,0,0]}
 setTransform(a,b,c,d,e,f){if(arguments.length<6)this.resetTransform();else this.m=[a,b,c,d,e,f]}
 transform(a,b,c,d,e,f){let [A,B,C,D,E,F]=this.m;this.m=[A*a+C*b,B*a+D*b,A*c+C*d,B*c+D*d,A*e+C*f+E,B*e+D*f+F]}
 rotate(t){const c=Math.cos(t),s=Math.sin(t);this.transform(c,s,-s,c,0,0)}
 translate(x,y){this.transform(1,0,0,1,x,y)}
 scale(x,y){this.transform(x,0,0,y,0,0)}
 beginPath(){this.path=[]}
 moveTo(x,y){this.path.push(0,x,y)}
 lineTo(x,y){this.path.push(1,x,y)}
 quadraticCurveTo(...v){this.path.push(2,...v)}
 bezierCurveTo(...v){this.path.push(3,...v)}
 closePath(){this.path.push(4)}
 rect(x,y,w,h){this.moveTo(x,y);this.lineTo(x+w,y);this.lineTo(x+w,y+h);this.lineTo(x,y+h);this.closePath()}
 roundRect(x,y,w,h){this.rect(x,y,w,h)}
 arc(x,y,r,a,b,ccw){this.ellipse(x,y,r,r,0,a,b,ccw)}
 ellipse(x,y,rx,ry,angle,a,b,ccw){
 let d=b-a,turn=Math.PI*2
 if(Math.abs(d)>=turn)d=ccw?-turn:turn;else if(ccw&&d>0)d-=turn;else if(!ccw&&d<0)d+=turn
 let n=Math.max(4,Math.min(80,Math.ceil(Math.abs(d)*Math.sqrt(Math.max(rx,ry)))))
 for(let j=0;j<=n;j++){let t=a+d*j/n,X=rx*Math.cos(t),Y=ry*Math.sin(t)
 this.path.push(this.path.length?1:0,x+X*Math.cos(angle)-Y*Math.sin(angle),y+X*Math.sin(angle)+Y*Math.cos(angle))}
 }
 clip(){}
 setLineDash(){}
 paint(path,brush,w=0,op=this.globalCompositeOperation){
 if(path.length)__draw(this.canvas.idn,path,style(brush),+this.globalAlpha,+w,String(op),this.m)
 }
 fill(p){this.paint(p?.path||this.path,this.fillStyle)}
 stroke(p){this.paint(p?.path||this.path,this.strokeStyle,this.lineWidth)}
 fillRect(x,y,w,h){this.paint([5,x,y,w,h],this.fillStyle)}
 clearRect(x,y,w,h){this.paint([5,x,y,w,h],'black',0,'clear')}
 strokeRect(x,y,w,h){this.paint([5,x,y,w,h],this.strokeStyle,this.lineWidth)}
 createLinearGradient(...args){return new Gradient(args)}
 createRadialGradient(...args){return new Gradient(args)}
 createConicGradient(...args){return new Gradient(args)}
 createImageData(w,h){return new ImageData(w,h)}
 getImageData(x,y,w,h){let im=new ImageData(w,h);im.data.set(__read(this.canvas.idn,x|0,y|0,w|0,h|0));return im}
 putImageData(im,x,y){__write(this.canvas.idn,new Uint8Array(im.data.buffer),x|0,y|0,im.width|0)}
 drawImage(src,...args){if(src?.idn!==undefined)__copy(this.canvas.idn,src.idn,args,+this.globalAlpha)}
 measureText(t){return {width:String(t).length*7}}
 fillText(t,x,y){__text(this.canvas.idn,String(t),+x,+y,style(this.fillStyle),String(this.font),String(this.textAlign))}
 strokeText(...p){this.fillText(...p)}
}
G.Path2D=class extends Context{constructor(){super(main)}}
G.CanvasPattern=class{};G.CanvasGradient=Gradient;G.CanvasRenderingContext2D=Context
// Dense pixel kernels use the same sites as the sampler, including off-grid
// LED positions. Keep nested loops sparse rather than crossing all x and y.
G.__sites=indices=>{
 G.__indices=indices
 const rows=G.__rows=[], cols=G.__cols=[]
 for(const i of indices){
  const y=Math.floor(i/320), x=i%320
  ;(rows[y]??=[]).push(x)
  ;(cols[x]??=[]).push(y)
 }
 G.__ys=Object.keys(rows).map(Number)
 G.__xs=Object.keys(cols).map(Number)
}
let n=0
class Canvas{
 constructor(w=320,h=200){this.idn=n++;this.width=w;this.height=h;this.style={};this.ctx=new Context(this)}
 getContext(kind){return kind==='2d'?this.ctx:null}
 getBoundingClientRect(){return {x:0,y:0,left:0,top:0,width:this.width,height:this.height}}
 get clientWidth(){return this.width}
 get clientHeight(){return this.height}
 addEventListener(){}
 removeEventListener(){}
 getAttribute(k){return this[k]??null}
 setAttribute(k,v){this[k]=v}
}
const canvases=G.__canvases.map(c=>Object.assign(new Canvas(),c))
const main=canvases[0]||new Canvas()
G.OffscreenCanvas=G.HTMLCanvasElement=Canvas
const meta=G.__fields.map(f=>({...f,getAttribute:key=>f[key]??null}))
G.document={body:{appendChild(){},style:{}},fonts:{ready:Promise.resolve()},hidden:false,
 addEventListener:G.addEventListener,removeEventListener:G.removeEventListener,
 getElementsByTagName:()=>canvases,getElementById:id=>canvases.find(c=>c.id===id)||main,querySelector:s=>s.startsWith("meta")?meta.find(f=>s.includes(f.property))||null:main,querySelectorAll:s=>s.startsWith("meta")?meta:canvases,createElement:()=>new Canvas()}
G.__ready=()=>{for(const n of ['DOMContentLoaded','load'])for(const cb of listeners[n]||[])cb()
 G.onload?.();G.onEngineReady?.();if(!G.onEngineReady)G.onReady?.()}
G.__idle=()=>raf.size===0 && timers.size===0
G.__tick=(t,audio,tap)=>{now=t;if(audio)Object.assign(engine.audio,audio);if(tap)G.onCanvasTapped?.(...tap)
 for(const [id,v] of [...timers])if(t>=v[0]){if(v[1])v[0]=t+v[1];else timers.delete(id);v[2](...v[3])}
 const callbacks=[...raf.values()];raf.clear();for(const f of callbacks)f(t)}
})()
