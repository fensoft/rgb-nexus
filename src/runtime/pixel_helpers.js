// Pixelblaze-specific math and array helpers, scoped to this pattern.
const E=Math.E,hypot3=Math.hypot,clockWeekday=()=>new Date().getDay()+1
const smoothstep=(a,b,x)=>{let t=clamp((x-a)/(b-a));return t*t*(3-2*t)}
let _wrap=[0,0,0],_rng=42
function setPerlinWrap(...args){_wrap=args}
function prngSeed(n){_rng=n|0}
function prng(n=1){_rng=(Math.imul(_rng,1664525)+1013904223)>>>0;return n*_rng/4294967296}
function _fbm(x,y,z,lac,gain,n,op){
 let out=0,amp=1
 for(let j=0;j<min(16,n);j++){out+=op(perlin(x,y,z))*amp;x*=lac;y*=lac;z*=lac;amp*=gain}
 return out
}
function perlinFbm(x,y,z,l,g,n){return _fbm(x,y,z,l,g,n,v=>v)}
function perlinRidge(x,y,z,l,g,offset,n){return _fbm(x,y,z,l,g,n,v=>(offset-abs(v))**2)}
function perlinTurbulence(x,y,z,l,g,n){return _fbm(x,y,z,l,g,n,abs)}
function arrayMutate(a,fn){for(let j=0;j<a.length;j++)a[j]=fn(a[j],j,a);return a}
function arraySortBy(a,fn){return a.sort((x,y)=>fn(x,y))}
Object.defineProperties(Array.prototype,{
 mutate:{value:function(fn){return arrayMutate(this,fn)}},
 sum:{value:function(){return this.reduce((a,b)=>a+b,0)}},
 mapTo:{value:function(dest,fn){for(let j=0;j<this.length;j++)dest[j]=fn(this[j],j,this);return dest}}
})
let _tz=0
function translate3D(x,y,z){translate(x,y);_tz+=z}
function scale3D(x,y,z){scale(x,y);_tz*=z}
function rotateZ(a){rotate(a)}
