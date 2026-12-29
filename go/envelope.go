package cubiceos

import (
	"errors"
	"math"
)

// EnvelopeBranch tells which phase has the fixed feed composition.
type EnvelopeBranch int

// Branches of a phase envelope.
const (
	// EnvelopeBubble keeps the liquid at the feed; the incipient phase is vapor.
	EnvelopeBubble EnvelopeBranch = iota
	// EnvelopeDew keeps the vapor at the feed; the incipient phase is liquid.
	EnvelopeDew
)

// EnvelopeOptions are the numerical controls of a finite regular branch segment. Step is the
// signed largest log-coordinate predictor displacement (finite, nonzero, |Step| <= 1; positive
// first raises the temperature). Points counts the samples, seed included, and must be positive.
type EnvelopeOptions[T Float] struct {
	Branch EnvelopeBranch
	Step   T
	Points int
}

// DefaultEnvelopeOptions gives the bubble branch, step 1/32 and the stated number of points.
func DefaultEnvelopeOptions[T Float](points int) EnvelopeOptions[T] {
	return EnvelopeOptions[T]{EnvelopeBubble, 1.0 / 32, points}
}

// EnvelopePoint is one converged point: T in K, P in Pa and the two compressibility factors.
type EnvelopePoint[T Float] struct{ T, P, ZLiquid, ZVapor T }

// EnvelopeSummary holds the count of written points and the sample index of the highest
// temperature and of the highest pressure (first on a tie; not a global curve maximum).
type EnvelopeSummary struct{ Written, MaxTemperature, MaxPressure int }

// EnvelopeWorkSize gives the work entries that PhaseEnvelope needs for n components,
// (n+2)^2 + 8(n+2) + 7n. Overflow gives the largest int.
func EnvelopeWorkSize(n int) int {
	if n < 0 || n > math.MaxInt32 {
		return math.MaxInt
	}
	m := n + 2
	return m*m + 8*m + 7*n
}

func envelopeFailed() error {
	return &NoConvergenceError{"regular envelope continuation failed or reached a singular boundary"}
}

type envCurve[T Float] struct {
	mix    *Mixture[T]
	feed   []T
	sum    T
	branch EnvelopeBranch
}

type envNewton[T Float] struct {
	matrix, r, trial, trialR, delta, pivot, eval, q, tangent, saved []T
}

func envNorm[T Float](r []T) T {
	var a T
	for _, v := range r {
		a = choose(abs(v) > a, abs(v), a)
	}
	return a
}

// evaluate fills r with the residuals at q and returns the point; eval keeps other at [3n:4n].
func (c *envCurve[T]) evaluate(q, r, work []T) (EnvelopePoint[T], error) {
	n := len(c.feed)
	var zero EnvelopePoint[T]
	t, err := value(exp(q[n]))
	if err != nil {
		return zero, err
	}
	p, err := value(exp(q[n+1]))
	if err != nil {
		return zero, err
	}
	if conditionsErr := firstError(checkPositive("t", t), checkPositive("p", p)); conditionsErr != nil {
		return zero, conditionsErr
	}
	mw, other, pl, pv := work[:3*n], work[3*n:4*n], work[4*n:5*n], work[5*n:6*n]
	var sum T
	for i, z := range c.feed {
		u := q[i]
		if c.branch == EnvelopeDew {
			u = -u
		}
		other[i], err = value(z / c.sum * exp(u))
		if err != nil {
			return zero, err
		}
		sum += other[i]
	}
	if err := checkPositive("incipient sum", sum); err != nil {
		return zero, err
	}
	for i := range other {
		other[i] /= sum
	}
	x, y := c.feed, other
	if c.branch == EnvelopeDew {
		x, y = other, c.feed
	}
	return c.phases(x, y, t, p, mw, pl, pv, func() error {
		for i := 0; i < n; i++ {
			v, err := value(q[i] + pv[i] - pl[i])
			if err != nil {
				return err
			}
			r[i] = v
		}
		v, err := value(ln(sum))
		r[n], r[n+1] = v, 0
		return err
	})
}

// phases finds both compressibility factors and ln phi, then calls fill.
func (c *envCurve[T]) phases(x, y []T, t, p T, mw, pl, pv []T, fill func() error) (EnvelopePoint[T], error) {
	var zero EnvelopePoint[T]
	px, err := MixtureParams(c.mix, x, t, mw)
	if err != nil {
		return zero, err
	}
	l := px.Reduced(t, p)
	py, err := MixtureParams(c.mix, y, t, mw)
	if err != nil {
		return zero, err
	}
	v := py.Reduced(t, p)
	zl, err := ZPhase(c.mix.Family(), l.A, l.B, PhaseLiquid)
	if err != nil {
		return zero, err
	}
	zv, err := ZPhase(c.mix.Family(), v.A, v.B, PhaseVapor)
	if err != nil {
		return zero, err
	}
	if err := firstError(LnPhi(c.mix, x, t, p, zl, mw, pl), LnPhi(c.mix, y, t, p, zv, mw, pv)); err != nil {
		return zero, err
	}
	if err := fill(); err != nil {
		return zero, err
	}
	return EnvelopePoint[T]{t, p, zl, zv}, nil
}

func (c *envCurve[T]) seed(t T, q, work []T) error {
	n := len(c.feed)
	scratch, other := work[:6*n], work[6*n:7*n]
	var p T
	var err error
	if c.branch == EnvelopeBubble {
		p, err = BubblePressure(c.mix, c.feed, t, scratch, other)
	} else {
		p, err = DewPressure(c.mix, c.feed, t, scratch, other)
	}
	if errors.Is(err, ErrNoConvergence) {
		return c.wilsonSeed(t, q)
	}
	if err != nil {
		return err
	}
	x, y := c.feed, other
	if c.branch == EnvelopeDew {
		x, y = other, c.feed
	}
	mw, pl, pv := scratch[:3*n], scratch[3*n:4*n], scratch[4*n:5*n]
	_, err = c.phases(x, y, t, p, mw, pl, pv, func() error { return nil })
	if err != nil {
		return err
	}
	for i := 0; i < n; i++ {
		q[i] = pl[i] - pv[i]
	}
	q[n], q[n+1] = ln(t), ln(p)
	return nil
}

func (c *envCurve[T]) wilsonSeed(t T, q []T) error {
	comps := c.mix.Components()
	p, err := wilsonSaturationPressure(comps, c.feed, t, c.branch == EnvelopeDew)
	if err != nil {
		return err
	}
	for i := range comps {
		if q[i], err = WilsonLnK(&comps[i], t, p); err != nil {
			return err
		}
	}
	q[len(c.feed)], q[len(c.feed)+1] = ln(t), ln(p)
	return nil
}

// envSolve is Gaussian elimination with partial pivoting; false means singular.
func envSolve[T Float](a, b, pivot []T) bool {
	n := len(b)
	for i := 0; i < n; i++ {
		row := i
		for r := i + 1; r < n; r++ {
			if abs(a[r*n+i]) >= abs(a[row*n+i]) {
				row = r
			}
		}
		for j := 0; j < n; j++ {
			a[i*n+j], a[row*n+j] = a[row*n+j], a[i*n+j]
		}
		b[i], b[row] = b[row], b[i]
		copy(pivot, a[i*n:(i+1)*n])
		diag := pivot[i]
		if diag == 0 || !isFinite(diag) {
			return false
		}
		rhs := b[i]
		for r := i + 1; r < n; r++ {
			ratio := a[r*n+i] / diag
			for j := i; j < n; j++ {
				a[r*n+j] -= ratio * pivot[j]
			}
			b[r] -= ratio * rhs
		}
	}
	for i := n - 1; i >= 0; i-- {
		var tail T
		for j := i + 1; j < n; j++ {
			tail += a[i*n+j] * b[j]
		}
		v := (b[i] - tail) / a[i*n+i]
		if !isFinite(v) {
			return false
		}
		b[i] = v
	}
	return true
}

func (s *envNewton[T]) jacobian(c *envCurve[T], q []T, coord int) error {
	m := len(q)
	for j, qj := range q {
		copy(s.trial, q)
		h := sqrt(epsilon[T]()) * (1 + abs(qj))
		s.trial[j] += h
		if _, err := c.evaluate(s.trial, s.trialR, s.eval); err != nil {
			return err
		}
		for i := 0; i < m-1; i++ {
			s.matrix[i*m+j] = (s.trialR[i] - s.r[i]) / h
		}
	}
	last := s.matrix[(m-1)*m : m*m]
	for j := range last {
		last[j] = 0
	}
	last[coord] = 1
	return nil
}

func (s *envNewton[T]) correct(c *envCurve[T], q []T, coord int, target T) error {
	tol := 4096 * epsilon[T]()
	m := len(q)
	for iter := 0; iter < 100; iter++ {
		point, err := c.evaluate(q, s.r, s.eval)
		if err != nil {
			return err
		}
		s.r[m-1] = q[coord] - target
		errNorm := envNorm(s.r)
		if errNorm <= tol {
			if envNorm(q[:len(c.feed)]) <= sqrt(sqrt(epsilon[T]())) && abs(point.ZVapor-point.ZLiquid) <= sqrt(epsilon[T]()) {
				return envelopeFailed()
			}
			return nil
		}
		if err := s.jacobian(c, q, coord); err != nil {
			return err
		}
		for i := range s.delta {
			s.delta[i] = -s.r[i]
		}
		if !envSolve(s.matrix, s.delta, s.pivot) {
			return envelopeFailed()
		}
		scale, accepted := T(1), false
		for !accepted {
			for j := range s.trial {
				s.trial[j] = q[j] + scale*s.delta[j]
			}
			if _, err := c.evaluate(s.trial, s.trialR, s.eval); err == nil {
				s.trialR[m-1] = s.trial[coord] - target
				accepted = envNorm(s.trialR) < errNorm
			}
			if accepted {
				break
			}
			scale *= 0.5
			if scale <= epsilon[T]() {
				return envelopeFailed()
			}
		}
		copy(q, s.trial)
	}
	return envelopeFailed()
}

func (s *envNewton[T]) tangentAt(c *envCurve[T], q, previous []T, coord int, tangent []T) (int, error) {
	if _, err := c.evaluate(q, s.r, s.eval); err != nil {
		return 0, err
	}
	if err := s.jacobian(c, q, coord); err != nil {
		return 0, err
	}
	for i := range tangent {
		tangent[i] = 0
	}
	tangent[len(tangent)-1] = 1
	if !envSolve(s.matrix, tangent, s.pivot) {
		return 0, envelopeFailed()
	}
	var dot T
	for i, v := range tangent {
		dot += v * previous[i]
	}
	scale := envNorm(tangent) * choose[T](dot < 0, -1, 1)
	best := 0
	for i := range tangent {
		tangent[i] /= scale
		if abs(tangent[i]) >= abs(tangent[best]) {
			best = i
		}
	}
	return best, nil
}

// PhaseEnvelope traces the bubble branch of the feed z from t0 in K with the default step 1/32
// and len(out) points. out gets the points and incipient len(out)*n incipient fractions.
func PhaseEnvelope[T Float](mix *Mixture[T], z []T, t0 T, work []T, out []EnvelopePoint[T], incipient []T) (EnvelopeSummary, error) {
	return PhaseEnvelopeWithOptions(mix, z, t0, DefaultEnvelopeOptions[T](len(out)), work, out, incipient)
}

// PhaseEnvelopeWithOptions traces a finite regular branch segment by continuation from the
// saturation seed at t0 in K. work needs EnvelopeWorkSize(n) entries. InvalidInputError names
// z, t, step, points, work, out or incipient; NoConvergenceError means a failed or singular
// step. On an error the summary holds the valid prefix of out and incipient.
func PhaseEnvelopeWithOptions[T Float](mix *Mixture[T], z []T, t0 T, options EnvelopeOptions[T], work []T, out []EnvelopePoint[T], incipient []T) (EnvelopeSummary, error) {
	n := mix.Count()
	sum, err := checkFractions("z", z, n)
	if err == nil {
		err = checkPositive("t", t0)
	}
	if err == nil && (!isFinite(options.Step) || options.Step == 0 || abs(options.Step) > 1) {
		err = &InvalidInputError{"step", "must be finite, nonzero, with absolute value <= 1"}
	}
	if err == nil {
		err = firstError(checkMinLen("points", options.Points, 1), checkMinLen("work", len(work), EnvelopeWorkSize(n)))
	}
	if err != nil {
		return EnvelopeSummary{}, err
	}
	m := n + 2
	parts := make([][]T, 0, 10)
	rest := work
	for _, size := range []int{m * m, m, m, m, m, m, m, 7 * n, m, m} {
		parts, rest = append(parts, rest[:size:size]), rest[size:]
	}
	s := &envNewton[T]{matrix: parts[0], r: parts[1], trial: parts[2], trialR: parts[3], delta: parts[4], pivot: parts[5], q: parts[6], eval: parts[7], tangent: parts[8], saved: parts[9]}
	curve := &envCurve[T]{mix, z, sum, options.Branch}
	summary, _, err := s.trace(curve, t0, options, out, incipient, nil)
	return summary, err
}

// trace walks one branch. A target (ln T, ln P, radius) ends the walk at the critical point.
func (s *envNewton[T]) trace(c *envCurve[T], t T, options EnvelopeOptions[T], out []EnvelopePoint[T], incipient []T, target *[3]T) (EnvelopeSummary, bool, error) {
	n := len(c.feed)
	var summary EnvelopeSummary
	var maxT, maxP, lastDistance T
	haveDistance := false
	coord := n
	for i := range s.tangent {
		s.tangent[i] = 0
	}
	s.tangent[n] = choose[T](options.Step > 0, 1, -1)
	step := abs(options.Step)
	for index := 0; index < options.Points; index++ {
		point, err := s.appendPoint(c, t, index, &coord, &step, out, incipient)
		if err != nil {
			if haveDistance && target != nil && lastDistance <= target[2]*8 {
				return summary, true, nil
			}
			return summary, false, err
		}
		if point.T > maxT {
			maxT, summary.MaxTemperature = point.T, index
		}
		if point.P > maxP {
			maxP, summary.MaxPressure = point.P, index
		}
		summary.Written++
		if target != nil {
			lastDistance = abs(ln(point.T)-target[0]) + abs(ln(point.P)-target[1])
			haveDistance = true
			if index > 0 && c.crossed(incipient, index) {
				summary.Written--
				return summary, true, nil
			}
			if lastDistance <= target[2]*0.5 && c.closeToFeed(incipient, index, target[2]) {
				return summary, true, nil
			}
		}
	}
	return summary, false, nil
}

// crossed is true when every incipient fraction moved from one side of the feed to the other.
func (c *envCurve[T]) crossed(incipient []T, index int) bool {
	n := len(c.feed)
	prev, now := incipient[(index-1)*n:index*n], incipient[index*n:(index+1)*n]
	for i, f := range c.feed {
		if (prev[i]-f/c.sum)*(now[i]-f/c.sum) >= 0 {
			return false
		}
	}
	return true
}

// closeToFeed is true when the incipient phase is within radius (relative) of the feed.
func (c *envCurve[T]) closeToFeed(incipient []T, index int, radius T) bool {
	n := len(c.feed)
	for i, f := range c.feed {
		feed := f / c.sum
		if abs(incipient[index*n+i]-feed) > radius*feed {
			return false
		}
	}
	return true
}

func (s *envNewton[T]) appendPoint(c *envCurve[T], t T, index int, coord *int, step *T, out []EnvelopePoint[T], incipient []T) (EnvelopePoint[T], error) {
	var zero EnvelopePoint[T]
	n := len(c.feed)
	if err := firstError(checkMinLen("out", len(out), index+1), checkMinLen("incipient", len(incipient)/n, index+1)); err != nil {
		return zero, err
	}
	q := s.q
	if index == 0 {
		if err := c.seed(t, q, s.eval); err != nil {
			return zero, err
		}
		if err := s.correct(c, q, *coord, q[*coord]); err != nil {
			return zero, err
		}
	} else {
		copy(s.saved, s.tangent)
		var err error
		if *coord, err = s.tangentAt(c, q, s.saved, *coord, s.tangent); err != nil {
			return zero, err
		}
		copy(s.saved, q)
		corrected := false
		digits := choose(is32[T](), 24, 53)
		for try := 0; try < digits; try++ {
			for j := range q {
				q[j] = s.saved[j] + *step*s.tangent[j]
			}
			target := q[*coord]
			if target == s.saved[*coord] {
				break
			}
			if s.correct(c, q, *coord, target) == nil {
				corrected = true
				break
			}
			*step *= 0.5
		}
		if !corrected {
			return zero, envelopeFailed()
		}
	}
	point, err := c.evaluate(q, s.r, s.eval)
	if err != nil {
		return zero, err
	}
	copy(incipient[index*n:(index+1)*n], s.eval[3*n:4*n])
	out[index] = point
	return point, nil
}
