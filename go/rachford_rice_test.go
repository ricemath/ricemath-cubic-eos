package cubiceos

import (
 "math"
 "testing"
)

func TestRachfordRiceReplayF64(t *testing.T) { replayRR[float64](t) }
func TestRachfordRiceReplayF32(t *testing.T) { replayRR[float32](t) }
func replayRR[T Float](t *testing.T) {
 t.Helper()
 functions := []func([]T)(T,error){
  func(a []T)(T,error) { c:=caseOf(float64(a[0])); return RachfordRice(caseSlice[T](c,"x"),caseSlice[T](c,"k")) },
  func(a []T)(T,error) {
   c:=caseOf(float64(a[0])); z,k:=caseSlice[T](c,"x"),caseSlice[T](c,"k")
   x,y:=make([]T,len(z)),make([]T,len(z))
   if err:=PhaseCompositions(z,k,a[1],x,y); err!=nil {return 0,err}
   i:=index(float64(a[2])); if i<len(z) {return x[i],nil}; return y[i-len(z)],nil
  },
 }
 for i,name:= range []string{"rachford_rice","phase_compositions"} {
  r:=replay(t,name,functions[i]); t.Logf("%s: %+v",name,r)
  require(t,[3]int{r.Rows,r.ErrorRows,r.XRows} == [][3]int{{10,3,7},{145,7,138}}[i],r)
 }
}
func TestRachfordRiceMaterialBalanceAndPhaseSums(t *testing.T) {
 for code:=20;code<=26;code++ {
  c:=caseOf(float64(code)); z,k:=c["x"],c["k"]
  v:=must(RachfordRice(z,k)); x,y:=make([]float64,len(z)),make([]float64,len(z))
  require(t,PhaseCompositions(z,k,v,x,y)==nil,code)
  var total,sx,sy float64
  for _,zi:=range z { total+=zi }
  for i:= range z {
   require(t,abs((1-v)*x[i]+v*y[i]-z[i]/total)<=64*epsilon[float64](),code,i)
   sx+=x[i];sy+=y[i]
  }
  require(t,abs(sx-1)<=float64(len(z))*64*epsilon[float64]() && abs(sy-1)<=float64(len(z))*64*epsilon[float64](),code,sx,sy)
 }
}
func TestRachfordRiceReciprocalKAndNegativeFlash(t *testing.T) {
 z:=[]float64{.5,.5}
 for _,k:=range [][]float64{{2,.5},{10,.1},{1.5,.2}} {
  v:=must(RachfordRice(z,k)); swapped:=must(RachfordRice(z,[]float64{1/k[0],1/k[1]}))
  require(t,abs(swapped-(1-v))<=64*epsilon[float64](),k,v,swapped)
 }
 require(t,must(RachfordRice(z,[]float64{1.2,.1}))<0,"negative flash")
}
