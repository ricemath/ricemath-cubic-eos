package cubiceos

import "math"

// FullEnvelopeOptions are the controls of FullPhaseEnvelope: Step in (0, 1] and the most
// points of each branch (positive).
type FullEnvelopeOptions[T Float] struct {
	Step   T
	Points int
}

// DefaultFullEnvelopeOptions gives step 1/32 and 64 points for each branch.
func DefaultFullEnvelopeOptions[T Float]() FullEnvelopeOptions[T] {
	return FullEnvelopeOptions[T]{1.0 / 32, 64}
}

// FullEnvelopeSummary describes a joined envelope: bubble samples, the critical point at
// CriticalIndex, then the dew samples in reverse. MaxTemperature and MaxPressure are refined
// by a golden-section search.
type FullEnvelopeSummary[T Float] struct {
	Written, CriticalIndex int
	Critical               CriticalResult[T]
	MaxTemperature         EnvelopePoint[T]
	MaxPressure            EnvelopePoint[T]
}

// FullEnvelopeWorkSize gives the work entries that FullPhaseEnvelope needs for n components.
func FullEnvelopeWorkSize(n int) int {
	a, b := EnvelopeWorkSize(n), CriticalWorkSize(n)
	if a > b {
		return a
	}
	return b
}

func (s *envNewton[T]) probe(c *envCurve[T], q, best []T, coord int, target T) (T, error) {
	n := len(c.feed)
	copy(q, best)
	q[coord] = target
	if err := s.correct(c, q, coord, target); err != nil {
		return 0, err
	}
	copy(best, q)
	return q[choose(coord == n+1, n, n+1)], nil
}

// refineExtreme finds by golden section the maximum of the other log coordinate along the branch.
func (s *envNewton[T]) refineExtreme(c *envCurve[T], q, best []T, coord int, a, b T) (EnvelopePoint[T], error) {
	phi := fromF64[T](0.6180339887498949)
	cc, d := b-phi*(b-a), a+phi*(b-a)
	fc, err := s.probe(c, q, best, coord, cc)
	if err != nil {
		return EnvelopePoint[T]{}, err
	}
	fd, err := s.probe(c, q, best, coord, d)
	if err != nil {
		return EnvelopePoint[T]{}, err
	}
	for i := 0; i < 80; i++ {
		if fc > fd {
			b, d, fd = d, cc, fc
			cc = b - phi*(b-a)
			fc, err = s.probe(c, q, best, coord, cc)
		} else {
			a, cc, fc = cc, d, fd
			d = a + phi*(b-a)
			fd, err = s.probe(c, q, best, coord, d)
		}
		if err != nil {
			return EnvelopePoint[T]{}, err
		}
	}
	if _, err := s.probe(c, q, best, coord, (a+b)*0.5); err != nil {
		return EnvelopePoint[T]{}, err
	}
	return c.evaluate(q, s.r, s.eval)
}

// checkFullEnvelope checks the arguments of FullPhaseEnvelope and gives the sum of z.
func checkFullEnvelope[T Float](z []T, t0 T, options FullEnvelopeOptions[T], work []T, out []EnvelopePoint[T], incipient []T, n int) (T, error) {
	sum, err := checkFractions("z", z, n)
	if err == nil {
		err = checkPositive("t", t0)
	}
	if err == nil && (!isFinite(options.Step) || options.Step <= 0 || options.Step > 1) {
		err = &InvalidInputError{"step", "must be finite, positive and at most 1"}
	}
	if err == nil {
		err = firstError(checkMinLen("points", options.Points, 1), checkMinLen("work", len(work), FullEnvelopeWorkSize(n)))
	}
	if err == nil && options.Points > (math.MaxInt-1)/2 {
		err = envelopeFailed()
	}
	if err != nil {
		return 0, err
	}
	need := 2*options.Points + 1
	return sum, firstError(checkMinLen("out", len(out), need), checkMinLen("incipient", len(incipient)/n, need))
}

// FullPhaseEnvelope traces the bubble and the dew branch from t0 in K to the critical point
// and joins them: bubble samples, the critical point, then the dew samples in reverse. out needs
// 2*Points+1 entries and incipient that many rows of n; work needs FullEnvelopeWorkSize(n).
// InvalidInputError names z, t, step, points, work, out or incipient; NoConvergenceError means
// a branch did not reach the critical point within Points.
func FullPhaseEnvelope[T Float](mix *Mixture[T], z []T, t0 T, options FullEnvelopeOptions[T], work []T, out []EnvelopePoint[T], incipient []T) (FullEnvelopeSummary[T], error) {
	var none FullEnvelopeSummary[T]
	n := mix.Count()
	sum, err := checkFullEnvelope(z, t0, options, work, out, incipient, n)
	if err != nil {
		return none, err
	}
	cp, err := CriticalPoint(mix, z, work)
	if err != nil {
		return none, err
	}
	target := [3]T{ln(cp.T), ln(cp.P), options.Step}
	m := n + 2
	parts := make([][]T, 0, 10)
	rest := work
	for _, size := range []int{m * m, m, m, m, m, m, m, 7 * n, m, m} {
		parts, rest = append(parts, rest[:size:size]), rest[size:]
	}
	s := &envNewton[T]{matrix: parts[0], r: parts[1], trial: parts[2], trialR: parts[3], delta: parts[4], pivot: parts[5], q: parts[6], eval: parts[7], tangent: parts[8], saved: parts[9]}
	var ends [2]int
	base := 0
	for k, branch := range []EnvelopeBranch{EnvelopeBubble, EnvelopeDew} {
		curve := &envCurve[T]{mix, z, sum, branch}
		opts := EnvelopeOptions[T]{branch, options.Step, options.Points}
		summary, reached, err := s.trace(curve, t0, opts, out[base:], incipient[base*n:], &target)
		if err != nil {
			return none, err
		}
		if !reached {
			return none, &NoConvergenceError{"a branch did not reach the critical point within points"}
		}
		ends[k] = summary.Written
		base += summary.Written
		if k == 0 {
			base++
		}
	}
	nb, nd := ends[0], ends[1]
	total := nb + 1 + nd
	reverseDew(out[nb+1:nb+1+nd], incipient[(nb+1)*n:(nb+1+nd)*n], n)
	zc := cp.P * cp.V / (fromF64[T](GasConstant) * cp.T)
	out[nb] = EnvelopePoint[T]{cp.T, cp.P, zc, zc}
	for i, f := range z {
		incipient[nb*n+i] = f / sum
	}
	return s.extrema(mix, z, sum, cp, nb, total, out, incipient)
}

// reverseDew puts the dew samples and their incipient rows in reverse order.
func reverseDew[T Float](dewOut []EnvelopePoint[T], dewInc []T, n int) {
	nd := len(dewOut)
	for i, j := 0, nd-1; i < j; i, j = i+1, j-1 {
		dewOut[i], dewOut[j] = dewOut[j], dewOut[i]
	}
	for i := 0; i < nd/2; i++ {
		for k := 0; k < n; k++ {
			dewInc[i*n+k], dewInc[(nd-1-i)*n+k] = dewInc[(nd-1-i)*n+k], dewInc[i*n+k]
		}
	}
}

func (s *envNewton[T]) extrema(mix *Mixture[T], z []T, sum T, cp CriticalResult[T], nb, total int, out []EnvelopePoint[T], incipient []T) (FullEnvelopeSummary[T], error) {
	n := len(z)
	var best [2]int
	for i, p := range out[:total] {
		if p.T > out[best[0]].T {
			best[0] = i
		}
		if p.P > out[best[1]].P {
			best[1] = i
		}
	}
	result := [2]EnvelopePoint[T]{out[best[0]], out[best[1]]}
	for slot, e := range [2]struct{ k, coord int }{{best[0], n + 1}, {best[1], n}} {
		branch, lo, hi := EnvelopeBubble, 1, nb-2
		if e.k >= nb {
			branch, lo, hi = EnvelopeDew, nb+2, total-2
		}
		if e.k < lo || e.k > hi || e.k == nb {
			continue
		}
		c := &envCurve[T]{mix, z, sum, branch}
		p := out[e.k]
		for i, f := range z {
			feed, o := f/sum, incipient[e.k*n+i]
			s.saved[i] = choose(branch == EnvelopeBubble, ln(o/feed), ln(feed/o))
		}
		s.saved[n], s.saved[n+1] = ln(p.T), ln(p.P)
		coordinate := func(i int) T { return choose(e.coord == n+1, ln(out[i].P), ln(out[i].T)) }
		c0, c1 := coordinate(e.k-1), coordinate(e.k+1)
		if c1 < c0 {
			c0, c1 = c1, c0
		}
		refined, err := s.refineExtreme(c, s.q, s.saved, e.coord, c0, c1)
		if err != nil {
			return FullEnvelopeSummary[T]{}, err
		}
		if (slot == 0 && refined.T > p.T) || (slot == 1 && refined.P > p.P) {
			result[slot] = refined
		}
	}
	return FullEnvelopeSummary[T]{total, nb, cp, result[0], result[1]}, nil
}
