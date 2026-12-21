mod fdlibm;
use std::io::Read;
fn log1p_or_null(value: f64) -> Option<f64> {
    if value <= -1.0 {
        None
    } else {
        Some(fdlibm::log1p(value))
    }
}

fn main() {
    let mut data = Vec::new();
    std::io::stdin().read_to_end(&mut data).unwrap();
    assert_eq!(data.len() % 17, 0);
    let mut original = [0_usize; 4];
    let mut errors = [0_usize; 4];
    let mut cases = [0_usize; 4];
    let mut nulls = 0;
    for (i, r) in data.as_chunks::<17>().0.iter().enumerate() {
        let group = if i < 25 {
            0
        } else if i < 65561 {
            1
        } else if i < 2065561 {
            2
        } else {
            3
        };
        let x = f64::from_be_bytes(r[0..8].try_into().unwrap());
        let expected = if r[8] != 0 {
            Some(u64::from_be_bytes(r[9..17].try_into().unwrap()))
        } else {
            nulls += 1;
            None
        };
        let baseline = if x <= -1.0 { None } else { Some(x.ln_1p().to_bits()) };
        if baseline != expected {
            if group < 2 && original[group] < 60 {
                println!("platform mismatch {x:?} {baseline:x?} expected {expected:x?}");
            }
            original[group] += 1;
        }
        let got = log1p_or_null(x).map(f64::to_bits);
        if got != expected {
            if errors[group] < 5 {
                println!(
                    "mismatch input={x:?} {:x} got={got:x?} expected={expected:x?}",
                    x.to_bits()
                );
            }
            errors[group] += 1;
        }
        cases[group] += 1;
    }
    println!(
        "cases={cases:?} mismatches={errors:?} NULL outputs={nulls} total={}",
        data.len() / 17
    );
    println!("platform ln_1p mismatches {original:?}");
    assert_eq!(cases, [25, 65536, 2000000, 72243]);
    assert_eq!(errors, [0; 4]);
}
