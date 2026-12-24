package cubiceos

import "math"

// dualN is the largest number of inputs of an uncertain form.
const dualN = 5

// dual is a value with its partial derivatives (forward mode); entries after the last input
// stay 0. Every operation applies the exact chain rule.
type dual struct {
	v float64
	d [dualN]float64
}

func dc(v float64) dual { return dual{v: v} }

func dvar(v float64, i int) dual {
	r := dual{v: v}
	r.d[i] = 1
	return r
}

func dvars(x []float64) []dual {
	r := make([]dual, len(x))
	for i, v := range x {
		r[i] = dvar(v, i)
	}
	return r
}

func lin(a dual, ca float64, b dual, cb float64, v float64) dual {
	r := dual{v: v}
	for i := range r.d {
		r.d[i] = ca*a.d[i] + cb*b.d[i]
	}
	return r
}

func (a dual) add(b dual) dual { return lin(a, 1, b, 1, a.v+b.v) }
func (a dual) sub(b dual) dual { return lin(a, 1, b, -1, a.v-b.v) }
func (a dual) mul(b dual) dual { return lin(a, b.v, b, a.v, a.v*b.v) }
func (a dual) div(b dual) dual { return lin(a, 1/b.v, b, -a.v/(b.v*b.v), a.v/b.v) }
func (a dual) neg() dual       { return lin(a, -1, dual{}, 0, -a.v) }

func (a dual) chain(v, slope float64) dual { return lin(a, slope, dual{}, 0, v) }

func (a dual) sqrt() dual {
	s := math.Sqrt(a.v)
	return a.chain(s, 0.5/s)
}

func (a dual) exp() dual {
	e := math.Exp(a.v)
	return a.chain(e, e)
}

func (a dual) ln() dual { return a.chain(math.Log(a.v), 1/a.v) }

func (a dual) pow(e dual) dual { return e.mul(a.ln()).exp() }
