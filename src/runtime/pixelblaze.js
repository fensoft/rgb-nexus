// Compatibility layer for Pixelblaze patterns, floating point, 22 × 6.
(()=>{
const ctx=document.querySelector('canvas').getContext('2d'),pixelCount=132
const {PI,sin,cos,tan,asin,acos,atan,atan2,abs,min,max,sqrt,pow,round,floor,ceil,hypot,exp,log,log2,sign,trunc}=Math
const PI2=2*PI,mod=(a,b)=>((a%b)+b)%b,frac=a=>mod(a,1),clamp=(x,l=0,h=1)=>max(l,min(h,x)),random=n=>Math.random()*n
const mix=(a,b,t)=>a+(b-a)*t,triangle=t=>1-abs(frac(t)*2-1),wave=t=>.5+.5*sin(t*PI2),square=(t,d=.5)=>+(frac(t)<d)
const array=n=>Array(max(0,min(65536,floor(n)||0))).fill(0),time=n=>frac(_elapsed/(65536*n||1))
const clockHour=()=>new Date().getHours(),clockMinute=()=>new Date().getMinutes(),clockSecond=()=>new Date().getSeconds()
let _elapsed=0,_matrix=[1,0,0,1,0,0],_palette=[],_color='#000'
function resetTransform(){_matrix=[1,0,0,1,0,0]}
function translate(x,y){_matrix[4]+=x;_matrix[5]+=y}
function scale(x,y=x){_matrix=_matrix.map((v,i)=>v*(i%2?y:x))}
function rotate(a){let m=_matrix.slice();for(let i=0;i<6;i+=2){_matrix[i]=m[i]*cos(a)-m[i+1]*sin(a);_matrix[i+1]=m[i]*sin(a)+m[i+1]*cos(a)}}
function rgb(r,g,b){_color='rgb('+[r,g,b].map(x=>round(255*clamp(x||0))).join(',')+')'}
function hsv(h,s,v){const f=n=>clamp(abs(mod(h*6+n,6)-3)-1);rgb(...[0,4,2].map(n=>v*mix(1,f(n),clamp(s))))}
function setPalette(p){_palette=p}
function paint(t,v=1){let p=_palette;if(p.length<8)return hsv(t,1,v);let j=4;while(j<p.length-4&&p[j]<t)j+=4;rgb(...[1,2,3].map(i=>v*mix(p[j-4+i],p[j+i],clamp((t-p[j-4])/(p[j]-p[j-4]||1)))))}
const _noise=new perlinNoise3d();_noise.noiseSeed(1);function perlin(x,y,z){return _noise.get(x,y,z)*2-1}
// Keep pattern globals separate from the renderer.
const _program=(function(){
/*SOURCE*/
return {before:typeof beforeRender==='function'?beforeRender:null,
draw:typeof render2D==='function'?render2D:typeof render3D==='function'?render3D:render,
/*CONTROLS*/
}
})()
let _last=performance.now()
function _tick(now){
let dt=clamp(now-_last,1,100)*hubTempo/100;_elapsed+=dt;_last=now
_program.audio?.()
_program.before?.(dt)
let [a,b,c,d,e,f]=_matrix
for(let idx=0;idx<pixelCount;idx++){
let u=(idx%22+.5)/22,v=(floor(idx/22)+.5)/6
_color='#000';_program.draw(idx,a*u+c*v+e,b*u+d*v+f,0)
ctx.fillStyle=_color;ctx.fillRect(floor(idx%22*320/22),floor(idx/22)*200/6,16,34)
}
requestAnimationFrame(_tick)}
requestAnimationFrame(_tick)
})()