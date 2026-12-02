//! Given fixture inputs, C calls preserve the core bits and independently mapped errors.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_cubic_eos::{self as e, Error, Float, Mixture};
use ricemath_cubic_eos_capi as c;
use std::collections::BTreeMap;

type Positions = &'static [(&'static str, i32)];
#[rustfmt::skip]
const FUNCTIONS: &[(&str, usize, Positions, &[&str])] = &[
    ("alpha",104,&[("family",0),("omega",1),("tr",2)],&["family","omega","tr","out"]),
    ("ln_phi",159,&[("tc",0),("pc",0),("omega",0),("comps",0),("kij",0),("family",0),("x",1),("t",3),("p",4),("z",5),("out",6)],&["mixture","x","x_len","t","p","z","out","out_len"]),
    ("ln_phi_shift",25,&[("c",0),("t",1),("p",2)],&["c","t","p","out"]),
    ("m_factor",43,&[("family",0),("omega",1)],&["family","omega","out"]),
    ("mixture_params",515,&[("tc",0),("pc",0),("omega",0),("comps",0),("kij",0),("family",0),("x",1),("t",3),("work",4)],&["mixture","x","x_len","t","work","work_len","out"]),
    ("omega_a",4,&[("family",0)],&["family","out"]), ("omega_b",4,&[("family",0)],&["family","out"]),
    ("phase_compositions",145,&[("z",0),("k",2),("v",4),("x",5),("y",6)],&["z","z_len","k","k_len","v","x","y","xy_len"]),
    ("pressure",200,&[("tc",0),("pc",0),("omega",0),("comps",0),("kij",0),("family",0),("x",1),("t",3),("v",4)],&["mixture","x","x_len","t","v","out"]),
    ("pt_flash",293,&[("tc",0),("pc",0),("omega",0),("comps",0),("kij",0),("family",0),("z",1),("t",3),("p",4),("x",5),("y",6)],&["mixture","z","z_len","t","p","x","y","xy_len","out"]),
    ("pure_a",126,&[("family",0),("tc",1),("pc",1),("omega",1),("t",2)],&["family","comp","t","out"]),
    ("pure_b",49,&[("family",0),("tc",1),("pc",1),("omega",1)],&["family","comp","out"]),
    ("pure_da_dt",126,&[("family",0),("tc",1),("pc",1),("omega",1),("t",2)],&["family","comp","t","out"]),
    ("rachford_rice",10,&[("z",0),("k",2)],&["z","z_len","k","k_len","out"]),
    ("residual_enthalpy",85,&[("tc",0),("pc",0),("omega",0),("comps",0),("kij",0),("family",0),("x",1),("t",3),("p",4),("z",5)],&["mixture","x","x_len","t","p","z","out"]),
    ("residual_entropy",85,&[("tc",0),("pc",0),("omega",0),("comps",0),("kij",0),("family",0),("x",1),("t",3),("p",4),("z",5)],&["mixture","x","x_len","t","p","z","out"]),
    ("residual_gibbs",85,&[("tc",0),("pc",0),("omega",0),("comps",0),("kij",0),("family",0),("x",1),("t",3),("p",4),("z",5)],&["mixture","x","x_len","t","p","z","out"]),
    ("translated_volume",13,&[("x",0),("c",2),("v",4)],&["x","x_len","c","c_len","v","out"]),
    ("wilson_k",104,&[("tc",0),("pc",0),("omega",0),("t",1),("p",2)],&["comp","t","p","out"]),
    ("wilson_ln_k",104,&[("tc",0),("pc",0),("omega",0),("t",1),("p",2)],&["comp","t","p","out"]),
    ("wilson_pressure",54,&[("tc",0),("pc",0),("omega",0),("t",1)],&["comp","t","out"]),
    ("z_phase",462,&[("family",0),("a",1),("b",2),("phase",3)],&["family","a","b","phase","out"]),
    ("z_roots",358,&[("family",0),("a",1),("b",2)],&["family","a","b","out"]),
];
#[rustfmt::skip]
fn expected_code(error: &Error, positions: Positions) -> Result<i32, String> {
    match error {
        Error::InvalidInput { name, .. } => positions.iter().find(|(n, _)| n == name)
            .map(|(_, p)| 1 + 256 * (p + 1)).ok_or_else(|| format!("unmapped error {name}")),
        Error::NoValue { .. } => Ok(2),
        Error::NoConvergence { .. } => Ok(3),
        other => Err(format!("unknown error {other:?}")),
    }
}
#[rustfmt::skip]
fn table(text: &str) -> Result<Vec<BTreeMap<&str, &str>>, String> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().ok_or("missing columns")?.split('\t').collect();
    lines.map(|line| {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != columns.len() { return Err(format!("bad row {line}")); }
        Ok(columns.iter().copied().zip(fields).collect())
    }).collect()
}
#[rustfmt::skip]
fn field<'a>(row: &BTreeMap<&str, &'a str>, name: &str) -> Result<&'a str, String> {
    row.get(name).copied().ok_or_else(|| format!("missing column {name}"))
}
#[rustfmt::skip]
fn numbers<T: Float>(text: &str) -> Result<Vec<T>, String> {
    if text == "-" { return Ok(Vec::new()); }
    text.split(',').map(|v| v.parse::<f64>().map(T::from_f64).map_err(|err| format!("{v}: {err}"))).collect()
}
#[rustfmt::skip]
fn integer<T: Float>(v: T) -> i32 { v.to_f64().to_string().parse().expect("integer code") }
#[rustfmt::skip]
fn family<T: Float>(v: T) -> e::Family {
    match integer(v) { 0 => e::Family::VanDerWaals, 1 => e::Family::Srk, 2 => e::Family::Pr, 3 => e::Family::Pr78, _ => panic!("family") }
}
#[rustfmt::skip]
fn phase<T: Float>(v: T) -> e::Phase {
    match integer(v) { 0 => e::Phase::Liquid, 1 => e::Phase::Vapor, 2 => e::Phase::Stable, _ => panic!("phase") }
}
#[rustfmt::skip]
trait Bits: Float { #[rustfmt::skip]
fn bits(self) -> u64; }
#[rustfmt::skip]
impl Bits for f64 { #[rustfmt::skip]
fn bits(self) -> u64 { self.to_bits() } }
#[rustfmt::skip]
impl Bits for f32 { #[rustfmt::skip]
fn bits(self) -> u64 { u64::from(self.to_bits()) } }
#[rustfmt::skip]
fn bits<T: Bits>(v: &[T]) -> Vec<u64> { v.iter().map(|v| v.bits()).collect() }
fn zero_detail() -> c::RmCubiceosErrorDetail {
    // SAFETY: all zero bytes are a valid value of this plain struct.
    unsafe { core::mem::zeroed() }
}
fn dirty() -> c::RmCubiceosErrorDetail {
    // SAFETY: the struct holds only integers, floats and char arrays, so every byte pattern is valid.
    unsafe { core::mem::transmute([0xA5_u8; size_of::<c::RmCubiceosErrorDetail>()]) }
}
#[derive(Debug)]
#[rustfmt::skip]
struct Check { want: Result<Vec<u64>, Error>, code: i32, detail: c::RmCubiceosErrorDetail, again: i32, got: Vec<u64>, markers: Vec<u64> }
#[rustfmt::skip]
impl Check {
    fn verify(&self, positions: Positions, names: &[&str], error: &str) -> Result<(), String> {
        let (code, want) = match &self.want {
            Ok(v) => { if error != "-" { return Err(format!("expected {error}, core succeeded")); }
 if self.detail != zero_detail() { return Err(format!("detail not zero {:?}", self.detail)); } (0, v) }
            Err(e) => {
                let matches = match e { Error::InvalidInput { name, .. } => error == format!("InvalidInput:{name}"), Error::NoValue { .. } => error == "NoValue", Error::NoConvergence { .. } => error == "NoConvergence", _ => false };
                if !matches { return Err(format!("fixture {error}, core {e:?}")); }
                let want = c::fault_of(e, names).detail();
                if self.detail != want || self.detail.code != self.code { return Err(format!("detail {:?} != {want:?}", self.detail)); }
                if self.again != self.code { return Err(format!("null detail code {} != {}", self.again, self.code)); }
                (expected_code(e, positions)?, &self.markers)
            }
        };
        if self.code != code || &self.got != want { return Err(format!("code {} != {code}, bits {:?} != {want:?}", self.code, self.got)); }
        Ok(())
    }
}
#[rustfmt::skip]
macro_rules! call {
    ($ty:ident, $f64:ident, $f32:ident, $($arg:expr),*) => {{
        let mut d = dirty();
        // SAFETY: pointers borrow live, nonoverlapping local storage of the stated lengths; detail is a live struct.
        let code = unsafe { call_fn!($ty, $f64, $f32)($($arg,)* &raw mut d) };
        // An error leaves the outputs at their markers, so the same arguments are fresh outputs.
        // SAFETY: as above; detail is null.
        let again = if code == 0 { 0 } else { unsafe { call_fn!($ty, $f64, $f32)($($arg,)* null_mut()) } };
        (code, d, again)
    }};
}
#[rustfmt::skip]
macro_rules! call_fn { (f64, $f64:ident, $f32:ident) => { c::$f64 }; (f32, $f64:ident, $f32:ident) => { c::$f32 }; }
#[rustfmt::skip]
macro_rules! scalar {
    ($ty:ident, $core:expr, $c64:ident, $c32:ident, $($arg:expr),*) => {{
        let mut out: $ty = 7.0;
        let want = $core.map(|v: $ty| vec![v.bits()]);
        let (code,detail,again) = call!($ty, $c64, $c32, $($arg,)* &raw mut out);
        Check { want, code,detail,again, got: vec![out.bits()], markers: vec![<$ty>::bits(7.0)] }
    }};
}
// Each scalar argument shape supplies its own core and C argument ordering.
#[rustfmt::skip]
macro_rules! family_value { ($t:ident,$core:path,$c64:ident,$c32:ident,$f:expr) => { scalar!($t,Ok($core(family($f))),$c64,$c32,integer($f)) }; }
#[rustfmt::skip]
macro_rules! family_real { ($t:ident,$core:path,$c64:ident,$c32:ident,$f:expr,$v:expr) => { scalar!($t,$core(family($f),$v),$c64,$c32,integer($f),$v) }; }
#[rustfmt::skip]
macro_rules! family_reals { ($t:ident,$core:path,$c64:ident,$c32:ident,$f:expr,$v:expr,$w:expr) => { scalar!($t,$core(family($f),$v,$w),$c64,$c32,integer($f),$v,$w) }; }
#[rustfmt::skip]
macro_rules! family_phase { ($t:ident,$core:path,$c64:ident,$c32:ident,$f:expr,$a:expr,$b:expr,$p:expr) => { scalar!($t,$core(family($f),$a,$b,phase($p)),$c64,$c32,integer($f),$a,$b,integer($p)) }; }
#[rustfmt::skip]
macro_rules! pure_call { ($t:ident,$core:path,$c64:ident,$c32:ident,$f:expr,$comp:expr,$cc:expr $(,$temp:expr)?) => { scalar!($t,$core(family($f),$comp $(,$temp)?),$c64,$c32,integer($f),$cc $(,$temp)?) }; }
#[rustfmt::skip]
macro_rules! wilson_call { ($t:ident,$core:path,$c64:ident,$c32:ident,$comp:expr,$cc:expr,$temp:expr $(,$p:expr)?) => { scalar!($t,$core($comp,$temp $(,$p)?),$c64,$c32,$cc,$temp $(,$p)?) }; }
#[rustfmt::skip]
macro_rules! three_reals { ($t:ident,$core:path,$c64:ident,$c32:ident,$a:expr,$b:expr,$d:expr) => { scalar!($t,$core($a,$b,$d),$c64,$c32,$a,$b,$d) }; }
#[rustfmt::skip]
macro_rules! translated_call { ($t:ident,$core:path,$c64:ident,$c32:ident,$x:expr,$c:expr,$v:expr) => { scalar!($t,$core($x,$c,$v),$c64,$c32,$x.as_ptr(),$x.len(),$c.as_ptr(),$c.len(),$v) }; }
#[rustfmt::skip]
macro_rules! rr_call { ($t:ident,$core:path,$c64:ident,$c32:ident,$x:expr,$k:expr) => { scalar!($t,$core($x,$k),$c64,$c32,$x.as_ptr(),$x.len(),$k.as_ptr(),$k.len()) }; }
#[rustfmt::skip]
macro_rules! residual_call { ($t:ident,$core:path,$c64:ident,$c32:ident,$mix:expr,$cm:expr,$x:expr,$w:expr,$temp:expr,$p:expr $(,$z:expr)?) => { scalar!($t,$mix.and_then(|m| $core(&m,$x,$temp,$p $(,$z)?,$w)),$c64,$c32,$cm,$x.as_ptr(),$x.len(),$temp,$p $(,$z)?) }; }
#[rustfmt::skip]
macro_rules! replay_type {
    ($module:ident, $ty:ident, $text:expr) => {
        mod $module {
            use super::*;
            type T = $ty;
            fn pure(name: &str, a: &[T]) -> Check {
                
                let cc = c::RmCubiceosComponent { tc: a[1], pc: a[2], omega: a[3] };
                let comp = e::Component { tc: cc.tc, pc: cc.pc, omega: cc.omega };
                match name {
                    "pure_a" => pure_call!($ty,e::pure_a,rm_cubiceos_pure_a,rm_cubiceos_pure_a_f32,a[0],&comp,&raw const cc,a[4]),
                    "pure_da_dt" => pure_call!($ty,e::pure_da_dt,rm_cubiceos_pure_da_dt,rm_cubiceos_pure_da_dt_f32,a[0],&comp,&raw const cc,a[4]),
                    _ => pure_call!($ty,e::pure_b,rm_cubiceos_pure_b,rm_cubiceos_pure_b_f32,a[0],&comp,&raw const cc),
                }
            }
            fn simple(name: &str, a: &[T], case: &BTreeMap<String,Vec<T>>) -> Check {
                match name {
                    "omega_a" => family_value!($ty,e::omega_a::<T>,rm_cubiceos_omega_a,rm_cubiceos_omega_a_f32,a[0]),
                    "omega_b" => family_value!($ty,e::omega_b::<T>,rm_cubiceos_omega_b,rm_cubiceos_omega_b_f32,a[0]),
                    "m_factor" => family_real!($ty,e::m_factor,rm_cubiceos_m_factor,rm_cubiceos_m_factor_f32,a[0],a[1]),
                    "alpha" => family_reals!($ty,e::alpha,rm_cubiceos_alpha,rm_cubiceos_alpha_f32,a[0],a[1],a[2]),
                    "z_phase" => family_phase!($ty,e::z_phase,rm_cubiceos_z_phase,rm_cubiceos_z_phase_f32,a[0],a[1],a[2],a[3]),
                    "ln_phi_shift" => three_reals!($ty,e::ln_phi_shift,rm_cubiceos_ln_phi_shift,rm_cubiceos_ln_phi_shift_f32,a[0],a[1],a[2]),
                    "translated_volume" => { let (x, shifts) = (&case["x"], &case["c"]); translated_call!($ty,e::translated_volume,rm_cubiceos_translated_volume,rm_cubiceos_translated_volume_f32,x,shifts,a[1]) }
                    "rachford_rice" => { let (x,k) = (&case["x"],&case["k"]); rr_call!($ty,e::rachford_rice,rm_cubiceos_rachford_rice,rm_cubiceos_rachford_rice_f32,x,k) }
                    "pure_a" | "pure_b" | "pure_da_dt" => pure(name,a),
                    _ => {
                        let cc = c::RmCubiceosComponent { tc:a[0],pc:a[1],omega:a[2] };
                        let comp = e::Component { tc:cc.tc,pc:cc.pc,omega:cc.omega };
                        match name {
                            "wilson_k" => wilson_call!($ty,e::wilson_k,rm_cubiceos_wilson_k,rm_cubiceos_wilson_k_f32,&comp,&raw const cc,a[3],a[4]),
                            "wilson_ln_k" => wilson_call!($ty,e::wilson_ln_k,rm_cubiceos_wilson_ln_k,rm_cubiceos_wilson_ln_k_f32,&comp,&raw const cc,a[3],a[4]),
                            "wilson_pressure" => wilson_call!($ty,e::wilson_pressure,rm_cubiceos_wilson_pressure,rm_cubiceos_wilson_pressure_f32,&comp,&raw const cc,a[3]),
                            _ => panic!("unexpected function {name}"),
                        }
                    }
                }
            }
            fn vectors(name: &str, a: &[T], case: &BTreeMap<String,Vec<T>>, empty_null: bool) -> Check {
                if name == "z_roots" {
                    let mut out = c::RmCubiceosRoots { count:99,z:[7.0;3] };
                    let pack = |count: usize,z: &[T]| { let mut v = vec![u64::try_from(count).unwrap()]; v.extend(bits(z)); v };
                    let markers = pack(out.count,&out.z);
                    let want = e::z_roots(family(a[0]),a[1],a[2]).map(|r| pack(r.count,&r.z));
                    let (code,detail,again) = call!($ty,rm_cubiceos_z_roots,rm_cubiceos_z_roots_f32,integer(a[0]),a[1],a[2],&raw mut out);
                    return Check { want,code,detail,again,got:pack(out.count,&out.z),markers };
                }
                let x = &case["x"]; let n = x.len();
                let (mut ox,mut oy) = (vec![7.0;n],vec![8.0;n]);
                let markers = [bits(&ox),bits(&oy)].concat();
                if name == "phase_compositions" {
                    let k = &case["k"];
                    let want = e::phase_compositions(x,k,a[1],&mut ox,&mut oy).map(|()| [bits(&ox),bits(&oy)].concat());
                    ox.fill(7.0); oy.fill(8.0);
                    let (code,detail,again) = call!($ty,rm_cubiceos_phase_compositions,rm_cubiceos_phase_compositions_f32,x.as_ptr(),n,k.as_ptr(),k.len(),a[1],ox.as_mut_ptr(),oy.as_mut_ptr(),n);
                    return Check { want,code,detail,again,got:[bits(&ox),bits(&oy)].concat(),markers };
                }
                mixture(name,a,case,empty_null)
            }
            fn mixture(name: &str, a: &[T], case: &BTreeMap<String,Vec<T>>, empty_null: bool) -> Check {
                let comps: Vec<_> = case["tc"].iter().zip(&case["pc"]).zip(&case["omega"]).map(|((&tc,&pc),&omega)| e::Component {tc,pc,omega}).collect();
                let cc: Vec<_> = comps.iter().map(|v| c::RmCubiceosComponent {tc:v.tc,pc:v.pc,omega:v.omega}).collect();
                let (x,kij) = (&case["x"],&case["kij"]); let n = comps.len();
                let cm = c::RmCubiceosMixture { comps:cc.as_ptr(),comps_len:n,kij:if empty_null && kij.is_empty() {null()} else {kij.as_ptr()},kij_len:kij.len(),family:integer(a[0]) };
                let mix = Mixture::new(family(a[0]),&comps,kij);
                let mut work = vec![7.0;3*n];
                match name {
                    "mixture_params" => {
                        let mut out = c::RmCubiceosMixParams {a:7.0,b:8.0,da_dt:9.0};
                        let pack = |p: &c::RmCubiceosMixParams<T>,w: &[T]| [bits(&[p.a,p.b,p.da_dt]),bits(w)].concat();
                        let markers = pack(&out,&work);
                        let want = mix.and_then(|m| e::mixture_params(&m,x,a[2],&mut work)).map(|p| pack(&c::RmCubiceosMixParams {a:p.a,b:p.b,da_dt:p.da_dt},&work));
                        work.fill(7.0);
                        let (code,detail,again) = call!($ty,rm_cubiceos_mixture_params,rm_cubiceos_mixture_params_f32,&raw const cm,x.as_ptr(),x.len(),a[2],work.as_mut_ptr(),work.len(),&raw mut out);
                        Check {want,code,detail,again,got:pack(&out,&work),markers}
                    }
                    "ln_phi" => {
                        let mut out = vec![7.0;n]; let markers = bits(&out);
                        let want = mix.and_then(|m| e::ln_phi(&m,x,a[2],a[3],a[4],&mut work,&mut out)).map(|()| bits(&out));
                        out.fill(7.0);
                        let (code,detail,again) = call!($ty,rm_cubiceos_ln_phi,rm_cubiceos_ln_phi_f32,&raw const cm,x.as_ptr(),x.len(),a[2],a[3],a[4],out.as_mut_ptr(),n);
                        Check {want,code,detail,again,got:bits(&out),markers}
                    }
                    "pressure" => residual_call!($ty,e::pressure,rm_cubiceos_pressure,rm_cubiceos_pressure_f32,mix,&raw const cm,x,&mut work,a[2],a[3]),
                    "residual_enthalpy" => residual_call!($ty,e::residual_enthalpy,rm_cubiceos_residual_enthalpy,rm_cubiceos_residual_enthalpy_f32,mix,&raw const cm,x,&mut work,a[2],a[3],a[4]),
                    "residual_entropy" => residual_call!($ty,e::residual_entropy,rm_cubiceos_residual_entropy,rm_cubiceos_residual_entropy_f32,mix,&raw const cm,x,&mut work,a[2],a[3],a[4]),
                    "residual_gibbs" => residual_call!($ty,e::residual_gibbs,rm_cubiceos_residual_gibbs,rm_cubiceos_residual_gibbs_f32,mix,&raw const cm,x,&mut work,a[2],a[3],a[4]),
                    _ => {
                        let mut out = c::RmCubiceosFlash {v:7.0,z_liquid:8.0,z_vapor:9.0,phase:-9,iterations:99};
                        let (mut ox,mut oy) = (vec![7.0;n],vec![8.0;n]);
                        let pack = |p: &c::RmCubiceosFlash<T>,x: &[T],y: &[T]| { let mut v = [bits(&[p.v,p.z_liquid,p.z_vapor]),bits(x),bits(y)].concat(); v.extend([u64::from(u32::from_ne_bytes(p.phase.to_ne_bytes())),u64::from(p.iterations)]); v };
                        let markers = pack(&out,&ox,&oy); let mut fw = vec![7.0;e::FLASH_WORK*n];
                        let want = mix.and_then(|m| e::pt_flash(&m,x,a[2],a[3],&mut fw,&mut ox,&mut oy)).map(|p| pack(&c::RmCubiceosFlash {v:p.v,z_liquid:p.z_liquid,z_vapor:p.z_vapor,phase:c::flash_phase_code(p.phase),iterations:p.iterations},&ox,&oy));
                        ox.fill(7.0); oy.fill(8.0);
                        let (code,detail,again) = call!($ty,rm_cubiceos_pt_flash,rm_cubiceos_pt_flash_f32,&raw const cm,x.as_ptr(),x.len(),a[2],a[3],ox.as_mut_ptr(),oy.as_mut_ptr(),n,&raw mut out);
                        Check {want,code,detail,again,got:pack(&out,&ox,&oy),markers}
                    }
                }
            }
            #[test]
            fn replay() -> Result<(),String> {
                let file = if T::MANTISSA_DIGITS == 53 {"values.tsv"} else {"values_f32.tsv"};
                let cases = table(include_str!("../../tests/fixtures/cases.tsv"))?;
                let mut case_map: BTreeMap<i32,BTreeMap<String,Vec<T>>> = BTreeMap::new();
                for row in cases { let key = field(&row,"case")?.parse::<i32>().map_err(|e| e.to_string())?; case_map.entry(key).or_default().insert(field(&row,"field")?.to_string(),numbers(field(&row,"values")?)?); }
                for case in case_map.values_mut() { for field in ["tc","pc","omega","kij","x","k","c"] { case.entry(field.to_string()).or_default(); } }
                let mut counts = BTreeMap::<&str,(usize,usize)>::new(); let mut failures = Vec::new();
                for row in table($text)? {
                    let name = field(&row,"function")?;
                    let Some((_,_,positions,names)) = FUNCTIONS.iter().find(|(n,..)| *n == name) else {continue};
                    let mut a = vec![0.0;7];
                    for (i,v) in a.iter_mut().enumerate() { let text = field(&row,&format!("a{}",i+1))?; if text != "-" { *v = numbers::<T>(text)?[0]; } }
                    let case_pos = match name {"translated_volume"|"rachford_rice"|"phase_compositions" => Some(0),"mixture_params"|"ln_phi"|"pressure"|"pt_flash"|"residual_enthalpy"|"residual_entropy"|"residual_gibbs" => Some(1),_ => None};
                    let empty = BTreeMap::new();
                    let case = match case_pos {Some(i) => case_map.get(&integer(a[i])).ok_or("missing case")?,None => &empty};
                    for empty_null in [true,false] {
                        let check = if matches!(name,"z_roots"|"phase_compositions"|"mixture_params"|"ln_phi"|"pressure"|"pt_flash"|"residual_enthalpy"|"residual_entropy"|"residual_gibbs") {vectors(name,&a,case,empty_null)} else {simple(name,&a,case)};
                        if empty_null { let count = counts.entry(name).or_default(); count.0 += 1; count.1 += usize::from(check.want.is_err()); }
                        if let Err(err) = check.verify(positions,names,field(&row,"error")?) { if failures.len()<20 {failures.push(format!("{file} {name} {a:?}: {err}"));} }
                    }
                }
                for &(name,want,..) in FUNCTIONS { let got = counts.get(name).ok_or_else(|| format!("no rows of {name}"))?; println!("{} {name}: {} rows, {} errors",stringify!($ty),got.0,got.1); assert_eq!(got.0,want,"{name}"); }
                let totals = counts.values().fold((0,0),|a,b| (a.0+b.0,a.1+b.1));
                println!("{}: {} rows, {} error rows",stringify!($ty),totals.0,totals.1);
                assert_eq!(totals,(3153,291));
                assert!(failures.is_empty(),"{}",failures.join("\n")); Ok(())
            }
        }
    };
}
replay_type!(double, f64, include_str!("../../tests/fixtures/values.tsv"));
replay_type!(
    single,
    f32,
    include_str!("../../tests/fixtures/values_f32.tsv")
);
