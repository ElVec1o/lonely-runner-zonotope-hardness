// TEST C (SIG1 T3): exact ML_forall(V) = min_s max_t min_i ||t v_i + s_i||, s_1=0 (translation t->t+tau shifts s by tau*v).
// Method 1: certified branch and bound over s in [0,1)^{n-1} (sup-norm Lipschitz 1, boxes centred at dyadic points; F evaluated EXACTLY with candidate set t=(kD-p_i-p_j)/(D(v_i+v_j))).
// Method 2: vertex enumeration of the arrangement in s: hyperplanes A.s = beta mod 1, beta in {0,1/2}, A from eliminating t between pairs of the equations
//   {v_i t + s_i in Z/2, (v_i+-v_j) t + s_i+-s_j in Z}; vertices = intersections of d=n-1 such hyperplanes, exact rational, F evaluated exactly. Enumerated inside the B&B survivor region.
// usage: testc ctrl | testc set v1,v2,... | testc all
type U = u64;
fn gcd(a: U, b: U) -> U { if b == 0 { a } else { gcd(b, a % b) } }
fn mls(u: &[U], p: &[U], n: U) -> (U, U) {
    let (mut bn, mut bd) = (0u64, 1u64);
    for i in 0..u.len() { for j in i..u.len() { let w = u[i] + u[j]; let l = n * w; let base = (p[i] + p[j]) % l;
        for k in 0..w { let r = (k * n + l - base) % l; let mut m = l; let mut ok = true;
            for q in 0..u.len() { let x = (r * u[q] + p[q] * w) % l; let d = if x < l - x { x } else { l - x }; if d < m { m = d; if m * bd <= bn * l { ok = false; break; } } }
            if ok && m * bd > bn * l { bn = m; bd = l; } } } }
    let g = gcd(bn, bd).max(1); (bn / g, bd / g) }
fn lt(a: (U, U), b: (U, U)) -> bool { (a.0 as u128) * (b.1 as u128) < (b.0 as u128) * (a.1 as u128) }
// F(s) for s_1 = 0, s_i = ps[i-1]/D
fn ff(v: &[U], ps: &[U], d: U) -> (U, U) { let mut p = vec![0u64]; p.extend_from_slice(ps); mls(v, &p, d) }
#[derive(Clone)] struct Res { ub: (U, U), lbmin: (U, U), nsurv: usize, level: u32, capped: bool, groups: Vec<(Vec<f64>, Vec<f64>)>, ubs: Vec<U>, ubd: U }
fn bnb(v: &[U], kmax: u32, cap: usize) -> Res {
    let d = v.len() - 1; let mut ub = (1u64, 1u64); let mut ubs = vec![0u64; d]; let mut ubd = 1u64;
    let mut boxes: Vec<Vec<u64>> = vec![vec![0u64; d]]; let mut lvl = 0u32; let mut lbmin = (0u64, 1u64); let mut capped = false;
    // level l: boxes of side 2^-l with integer coords a; centre = (2a+1)/2^(l+1)
    loop {
        let den = 1u64 << (lvl + 1); let mut surv: Vec<Vec<u64>> = vec![]; let mut vals: Vec<(U, U)> = vec![];
        for a in &boxes { let ps: Vec<u64> = a.iter().map(|x| 2 * x + 1).collect(); let f = ff(v, &ps, den); vals.push(f); if lt(f, ub) { ub = f; ubs = ps; ubd = den; } }
        // lb = F - 2^-(l+1) ; survive if lb < ub  <=> F - 1/den < ub
        let mut lbm: Option<(U, U)> = None;
        for (a, f) in boxes.iter().zip(vals.iter()) { // lb as fraction f.0/f.1 - 1/den = (f.0*den - f.1)/(f.1*den)
            let num = (f.0 as i128) * (den as i128) - f.1 as i128; let dd = f.1 as i128 * den as i128;
            if num * (ub.1 as i128) < (ub.0 as i128) * dd { surv.push(a.clone());
                let c = if num < 0 { (0u64, 1u64) } else { ((num as u128 / gcd128(num as u128, dd as u128)) as u64, (dd as u128 / gcd128(num as u128, dd as u128).max(1)) as u64) };
                if lbm.map_or(true, |m| lt(c, m)) { lbm = Some(c); } } }
        if let Some(m) = lbm { lbmin = m; }
        if lvl >= kmax || surv.is_empty() || surv.len() > cap { capped = surv.len() > cap;
            // group survivors by ancestor at level min(lvl,6)
            let gl = lvl.min(6); let side = 1.0 / (1u64 << lvl) as f64; let mut groups: std::collections::BTreeMap<Vec<u64>, (Vec<f64>, Vec<f64>)> = Default::default();
            for a in &surv { let key: Vec<u64> = a.iter().map(|x| x >> (lvl - gl)).collect(); let e = groups.entry(key).or_insert((vec![1e9; d], vec![-1e9; d]));
                for k in 0..d { let lo = a[k] as f64 * side; let hi = lo + side; if lo < e.0[k] { e.0[k] = lo; } if hi > e.1[k] { e.1[k] = hi; } } }
            return Res { ub, lbmin: if surv.is_empty() { ub } else { lbmin }, nsurv: surv.len(), level: lvl, capped, groups: groups.into_values().collect(), ubs, ubd }; }
        let mut next = vec![]; for a in &surv { for m in 0..(1u32 << d) { next.push((0..d).map(|k| 2 * a[k] + ((m >> k) & 1) as u64).collect::<Vec<u64>>()); } }
        boxes = next; lvl += 1; }
}
fn gcd128(a: u128, b: u128) -> u128 { if b == 0 { a } else { gcd128(b, a % b) } }
fn dets(m: &Vec<Vec<i128>>) -> (i128, Vec<Vec<i128>>) { // determinant and adjugate (adj such that M*adj = det*I), d<=3
    let d = m.len();
    if d == 1 { return (m[0][0], vec![vec![1]]); }
    if d == 2 { let det = m[0][0] * m[1][1] - m[0][1] * m[1][0]; return (det, vec![vec![m[1][1], -m[0][1]], vec![-m[1][0], m[0][0]]]); }
    let c = |r: usize, cc: usize| -> i128 { let rs: Vec<usize> = (0..3).filter(|&x| x != r).collect(); let cs: Vec<usize> = (0..3).filter(|&x| x != cc).collect();
        let minor = m[rs[0]][cs[0]] * m[rs[1]][cs[1]] - m[rs[0]][cs[1]] * m[rs[1]][cs[0]]; if (r + cc) % 2 == 0 { minor } else { -minor } };
    let det = m[0][0] * c(0, 0) + m[0][1] * c(0, 1) + m[0][2] * c(0, 2);
    let mut adj = vec![vec![0i128; 3]; 3]; for i in 0..3 { for j in 0..3 { adj[i][j] = c(j, i); } } (det, adj)
}
fn hyperplanes(v: &[U]) -> Vec<Vec<i128>> { let n = v.len(); let d = n - 1;
    let mut eqs: Vec<(i128, Vec<i128>)> = vec![]; let unit = |i: usize, sgn: i128, c: &mut Vec<i128>| { if i >= 1 { c[i - 1] += sgn; } };
    for i in 0..n { let mut c = vec![0i128; d]; unit(i, 1, &mut c); eqs.push((v[i] as i128, c)); }
    for i in 0..n { for j in i + 1..n { let mut c = vec![0i128; d]; unit(i, 1, &mut c); unit(j, 1, &mut c); eqs.push(((v[i] + v[j]) as i128, c));
        let mut c2 = vec![0i128; d]; unit(i, 1, &mut c2); unit(j, -1, &mut c2); eqs.push((v[i] as i128 - v[j] as i128, c2)); } }
    let mut hs: Vec<Vec<i128>> = vec![];
    for x in 0..eqs.len() { for y in x + 1..eqs.len() { let a: Vec<i128> = (0..d).map(|k| eqs[y].0 * eqs[x].1[k] - eqs[x].0 * eqs[y].1[k]).collect();
        if a.iter().all(|&z| z == 0) { continue; } let neg = a.iter().find(|&&z| z != 0).unwrap() < &0; let a: Vec<i128> = if neg { a.iter().map(|z| -z).collect() } else { a };
        if !hs.contains(&a) { hs.push(a); } } } hs }
fn vertex_min(v: &[U], res: &Res) -> ((U, U), usize) {
    let d = v.len() - 1; let hs = hyperplanes(v); let mut best = res.ub; let mut cnt = 0usize;
    let mut idx = vec![0usize; d];
    fn rec(v: &[U], hs: &Vec<Vec<i128>>, d: usize, start: usize, idx: &mut Vec<usize>, depth: usize, res: &Res, best: &mut (U, U), cnt: &mut usize) {
        if depth == d { let m: Vec<Vec<i128>> = idx.iter().map(|&i| hs[i].clone()).collect(); let (det, adj) = dets(&m); if det == 0 { return; }
            for (lo, hi) in &res.groups { for bm in 0..(1u32 << d) { // beta_k in {0,1/2}
                let beta: Vec<f64> = (0..d).map(|k| if (bm >> k) & 1 == 1 { 0.5 } else { 0.0 }).collect();
                let mut zr: Vec<(i128, i128)> = vec![]; let mut empty = false;
                for k in 0..d { let (mut l, mut h) = (0.0f64, 0.0f64); for j in 0..d { let c = m[k][j] as f64; if c >= 0.0 { l += c * lo[j]; h += c * hi[j]; } else { l += c * hi[j]; h += c * lo[j]; } }
                    let zl = (l - beta[k] - 1e-9).ceil() as i128; let zh = (h - beta[k] + 1e-9).floor() as i128; if zl > zh { empty = true; break; } zr.push((zl, zh)); }
                if empty { continue; }
                let mut z: Vec<i128> = zr.iter().map(|r| r.0).collect();
                loop { // w = 2(beta+z) ; s = adj w /(2 det)
                    let w: Vec<i128> = (0..d).map(|k| 2 * z[k] + if (bm >> k) & 1 == 1 { 1 } else { 0 }).collect();
                    let dd = 2 * det.abs(); let sg = if det < 0 { -1 } else { 1 };
                    let mut ps: Vec<u64> = vec![]; let mut inside = true;
                    for i in 0..d { let num: i128 = (0..d).map(|j| adj[i][j] * w[j]).sum::<i128>() * sg; let r = num.rem_euclid(dd); ps.push(r as u64);
                        let sv = num as f64 / dd as f64; if sv < lo[i] - 1e-9 || sv > hi[i] + 1e-9 { inside = false; } }
                    if inside { let g = ff(v, &ps, dd as u64); *cnt += 1; if lt(g, *best) { *best = g; } }
                    let mut k = 0; while k < d { z[k] += 1; if z[k] <= zr[k].1 { break; } z[k] = zr[k].0; k += 1; } if k == d { break; } } } } return; }
        for i in start..hs.len() { idx[depth] = i; rec(v, hs, d, i + 1, idx, depth + 1, res, best, cnt); } }
    rec(v, &hs, d, 0, &mut idx, 0, res, &mut best, &mut cnt); (best, cnt)
}
fn fr(a: (U, U)) -> f64 { a.0 as f64 / a.1 as f64 }
fn run(v: &[U], kmax: u32, cap: usize) -> (Res, (U, U)) { let r = bnb(v, kmax, cap); let (vm, c) = vertex_min(v, &r);
    println!("V={:?} BB level={} survivors={}{} ML_forall in [{:.6}, {}/{}={:.6}] (ub attained at s=p/{} p={:?}); vertex-enum min over survivor region = {}/{} = {:.6} ({} vertices evaluated) {}", v, r.level, r.nsurv, if r.capped {" CAPPED"} else {""}, fr(r.lbmin), r.ub.0, r.ub.1, fr(r.ub), r.ubd, r.ubs, vm.0, vm.1, fr(vm), c,
      if lt(vm, r.lbmin) { "DISCREPANCY: vertex value below certified lower bound" } else if lt(vm, r.ub) { "(vertex value strictly improves BB ub)" } else { "" }); (r, vm) }
fn main() { let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "set" => { let v: Vec<U> = a[2].split(',').map(|x| x.parse().unwrap()).collect(); let k: u32 = a[3].parse().unwrap(); run(&v, k, 3_000_000); }
        "snap" => { let v: Vec<U> = a[2].split(',').map(|x| x.parse().unwrap()).collect(); let k: u32 = a[3].parse().unwrap(); let dmax: u64 = a[4].parse().unwrap();
            let r = bnb(&v, k, 3_000_000); let d = v.len() - 1; let mut best = r.ub; let mut arg: (u64, Vec<u64>) = (r.ubd, r.ubs.clone());
            for dd in 1..=dmax { for (lo, hi) in &r.groups { let rg: Vec<(u64, u64)> = (0..d).map(|k| ((lo[k] * dd as f64 - 1e-9).ceil().max(0.0) as u64, (hi[k] * dd as f64 + 1e-9).floor() as u64)).collect();
                if rg.iter().any(|x| x.0 > x.1) { continue; } let mut p: Vec<u64> = rg.iter().map(|x| x.0).collect();
                loop { let g = ff(&v, &p, dd); if lt(g, best) { best = g; arg = (dd, p.clone()); }
                    let mut kk = 0; while kk < d { p[kk] += 1; if p[kk] <= rg[kk].1 { break; } p[kk] = rg[kk].0; kk += 1; } if kk == d { break; } } } }
            println!("SNAP V={:?} BB bracket [{:.6},{:.6}] ; min over rational s=p/D (D<={}) in survivor region = {}/{} = {:.6} at D={} p={:?} {}", v, fr(r.lbmin), fr(r.ub), dmax, best.0, best.1, fr(best), arg.0, arg.1, if lt(best, r.lbmin) { "DISCREPANCY below lb" } else { "" }); }
        "ctrl" => { for (v, e) in [(vec![1u64, 2, 3], (1u64, 4u64)), (vec![1, 2, 3, 4], (1, 5))] { let (r, vm) = run(&v, if v.len() == 3 { 13 } else { 10 }, 3_000_000); println!("   expected {}/{} : vertex value equal={} within BB bracket={}", e.0, e.1, vm == e, !lt(e, r.lbmin) && !lt(r.ub, e)); }
            let mut bad = 0; let mut tot = 0; for x in 1..=12u64 { for y in x + 1..=12 { let r = bnb(&[x, y], 16, 3_000_000); let (vm, _) = vertex_min(&[x, y], &r); let g = gcd(x, y); let e = (x + y - g, 2 * (x + y)); let e = { let gg = gcd(e.0, e.1); (e.0 / gg, e.1 / gg) }; tot += 1;
                let okb = !lt(e, r.lbmin) && !lt(r.ub, e); if vm != e || !okb { bad += 1; println!("TWO-SPEED MISMATCH {:?} vertex={:?} bb=[{},{}] formula={:?}", (x, y), vm, fr(r.lbmin), fr(r.ub), e); } }
            } println!("two-speed formula ML_forall = 1/2 - gcd/(2(a+b)) on all pairs <=12: {} of {} mismatched (vertex min and BB bracket)", bad, tot); }
        "all" => { let kmax3: u32 = 13; let kmax4: u32 = 9;
            for (n, kk) in [(3usize, kmax3), (4, kmax4)] { let mut idx: Vec<u64> = (1..=n as u64).collect();
                loop { let t0 = std::time::Instant::now(); run(&idx, kk, 3_000_000); eprintln!("done {:?} {:.1}s", idx, t0.elapsed().as_secs_f64());
                    let mut i = n; let mut adv = false; while i > 0 { i -= 1; if idx[i] < 8 - (n - 1 - i) as u64 { idx[i] += 1; for j in i + 1..n { idx[j] = idx[j - 1] + 1; } adv = true; break; } } if !adv { break; } } } }
        _ => {} } }
