// Original RGB Hub interpretations. Coordinates are normalized to the keyboard.
(()=>{
const ctx=document.querySelector('canvas').getContext('2d')
const {abs,min,max,sin,cos,floor,pow,hypot,atan2,PI,sqrt}=Math
const TAU=2*PI,fract=x=>x-floor(x),tri=x=>1-abs(fract(x)*2-1),wave=x=>.5+.5*sin(TAU*x)
const clamp=x=>max(0,min(1,x)),rand=x=>fract(sin(72.19*x+9)*43758.54),pulse=(d,w=.1)=>clamp(1-abs(d)/w)
const gen=new perlinNoise3d();gen.noiseSeed(33)
const noise=(x,y,t)=>gen.get(x,y,t)
const rgb=(h,v,s=1)=>'rgb('+[0,4,2].map(n=>Math.round(255*clamp(v)*(1-clamp(s)*clamp(min((fract(h)*6+n)%6,4-(fract(h)*6+n)%6))))).join(',')+')'
const hist=Array(22).fill(0),trail=Array(132).fill(0)
let last=0,start=performance.now()
function tick(now){
const t=(now-start)*.0004*tempo/100, k=scaleFx/100, power=gain/100
/*AUDIO*/
const beat=wave(t*3),sec=new Date().getSeconds()/60
if(now-last>65){last=now;hist.unshift(level);hist.pop()}
for(let i=0;i<132;i++){
 const col=i%22,row=floor(i/22),x=(col+.5)/22,y=(row+.5)/6,u=x-.5,v=y-.5,r=hypot(u,v),a=atan2(v,u)/TAU+.5
 const z=reverseFx?1-x:x, q=z*k,seed=rand(i), f=band(floor(z*180)),j=rand(i+floor(t*8)*133)
 let h=hueFx/360,s=1,b=1
 /*RECIPE*/
 ctx.fillStyle=rgb(h,b*power,s)
 ctx.fillRect(floor(col*320/22),floor(row*200/6),16,34)
}
requestAnimationFrame(tick)}
requestAnimationFrame(tick)
})()