// Given malformed Python calls, both precision forms preserve the protocol errors.
import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
const program = `
import pyrmathcubiceos as e
c = (e.Component(190.6, 4.6e6, .011), e.Component(305.3, 4.88e6, .099))
def rejects(fn, field):
    try:
        fn()
    except e.InvalidInputError as error:
        assert error.name == field, (field, error.name)
    else:
        raise AssertionError('accepted malformed ' + field)
for suffix in ('', '_f32'):
    pressure = getattr(e, 'pressure' + suffix)
    phase = getattr(e, 'z_phase' + suffix)
    tpd = getattr(e, 'tangent_plane_distance' + suffix)
    stability = getattr(e, 'stability_test' + suffix)
    for code in (-1, 4, 99):
        rejects(lambda: pressure(e.Mixture(code, c), [1.,1.], 300., .01, [0.]*6), 'family')
    for code in (-1, 3, 99):
        rejects(lambda: phase(2, .1, .01, code), 'phase')
    for size in (1, 3, 5):
        rejects(lambda: pressure(e.Mixture(2,c,tuple([0.]*size)), [1.,1.],300.,.01,[0.]*6), 'kij')
    mix = e.Mixture(2,c)
    rejects(lambda: tpd(mix,[1.],[1.,1.],300.,1e6,[0.]*12), 'z')
    rejects(lambda: tpd(mix,[1.,1.],[1.],300.,1e6,[0.]*12), 'w')
    assert int(e.Family.PR) == 2 and int(e.Phase.STABLE) == 2
    assert (mix.comps[0].tc,mix.comps[0].pc,mix.comps[0].omega) == (190.6,4.6e6,.011)
print('Python malformed shapes and codes: both precisions passed')
`;
const result = spawnSync('python3', ['-c', program], {
  env: { ...process.env, PYTHONPATH: resolve('python'),
    RICEMATH_CUBIC_EOS_LIB: resolve(process.argv[2] ?? 'target/release/libricemath_cubic_eos_capi.so') },
  encoding: 'utf8',
});
process.stdout.write(result.stdout ?? '');
process.stderr.write(result.stderr ?? '');
if (result.error) throw result.error;
process.exit(result.status ?? 1);
