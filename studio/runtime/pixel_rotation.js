// The input surface is a plane. Track its two basis vectors and origin in
// three dimensions, retaining the existing six XY matrix coefficients.
let _zu=0,_zv=0,_tz=0
function _tilt(axis,a){
 const s=Math.sin(a), c=Math.cos(a), z=[_zu,_zv,_tz]
 for(let j=0;j<3;j++){
  const i=2*j+axis, v=_matrix[i]
  _matrix[i]=v*c+z[j]*s
  z[j]=z[j]*c-v*s
 }
 ;[_zu,_zv,_tz]=z
}
function rotateX(a){_tilt(1,-a)}
function rotateY(a){_tilt(0,a)}
