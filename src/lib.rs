#![forbid(unsafe_code)]
pub fn resolve_waterfall(exit_c: i128, pref_c: i128, pref_sh: i128, com_sh: i128) -> Option<(i128, i128, i128, bool)> {
    if exit_c < 0 || pref_c < 0 || pref_sh < 0 || com_sh <= 0 { return None; }
    let pro = (exit_c * pref_sh) / (pref_sh + com_sh);
    let p_pay = pref_c.min(exit_c).max(pro);
    let rem = exit_c - p_pay;
    let per = rem / com_sh;
    let c_pay = per * com_sh;
    let dust = rem - c_pay;
    Some((p_pay, c_pay, dust, p_pay + c_pay + dust == exit_c))
}
#[cfg(test)]
mod tests { use super::*; #[test] fn t() { assert!(resolve_waterfall(1_200_000_000, 500_000_000, 2_000_000, 8_000_000).unwrap().3); } }
