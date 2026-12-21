use arrow::array::{Array, AsArray, Float64Array};
use arrow::datatypes::{DataType, Field, Float64Type};
use datafusion_common::ScalarValue;
use datafusion_expr::{ColumnarValue, ScalarFunctionArgs, ScalarUDFImpl};
use datafusion_spark::function::math::log1p::SparkLog1p;
use std::sync::Arc;

fn invoke(input: ColumnarValue, n: usize) -> ColumnarValue {
    let field = Arc::new(Field::new("v", DataType::Float64, true));
    SparkLog1p::default()
        .invoke_with_args(ScalarFunctionArgs {
            args: vec![input],
            arg_fields: vec![field.clone()],
            return_field: field,
            number_rows: n,
            config_options: Default::default(),
        })
        .unwrap()
}

fn check(name: &str, rows: &[(Option<f64>, Option<u64>)], scalar: bool) {
    let input: Float64Array = rows.iter().map(|(x, _)| *x).collect();
    let ColumnarValue::Array(result) =
        invoke(ColumnarValue::Array(Arc::new(input)), rows.len())
    else {
        panic!("expected an array");
    };
    let col = result.as_primitive::<Float64Type>();
    assert_eq!(col.len(), rows.len());
    let mut before = 0;
    let mut after = 0;
    let mut nulls = 0;
    for (i, ((x, expected), got)) in rows.iter().zip(col.iter()).enumerate() {
        nulls += usize::from(expected.is_none());
        let old = x.filter(|v| !(*v <= -1.0)).map(|v| v.ln_1p().to_bits());
        before += usize::from(old != *expected);
        if got.map(f64::to_bits) != *expected {
            if after < 4 {
                println!(
                    "{name} row={i} x={x:?} got={:x?} expected={expected:x?}",
                    got.map(f64::to_bits)
                );
            }
            after += 1;
        }
        if scalar {
            let value = ColumnarValue::Scalar(ScalarValue::Float64(*x));
            let ColumnarValue::Scalar(ScalarValue::Float64(result)) = invoke(value, 1)
            else {
                panic!("expected a scalar");
            };
            assert_eq!(
                result.map(f64::to_bits),
                *expected,
                "{name} row={i} x={x:?}"
            );
        }
    }
    println!(
        "{name} rows={} NULL outputs={nulls} platform ln_1p mismatches={before} SparkLog1p mismatches={after} scalars={scalar}",
        rows.len()
    );
    assert_eq!(after, 0);
}

#[test]
fn differential() {
    let dir = std::env::var("REFERENCE_DIR").unwrap();
    for (name, n, scalar) in [
        ("java", 2_137_804, false),
        ("spark_off", 65_564, true),
        ("spark_on", 65_564, true),
    ] {
        let bytes = std::fs::read(format!("{dir}/{name}.bin")).unwrap();
        assert_eq!(bytes.len(), n * 17);
        let rows: Vec<_> = bytes
            .chunks_exact(17)
            .map(|r| {
                let value =
                    (r[8] != 2).then(|| f64::from_be_bytes(r[..8].try_into().unwrap()));
                let expected =
                    (r[8] == 1).then(|| u64::from_be_bytes(r[9..].try_into().unwrap()));
                (value, expected)
            })
            .collect();
        check(name, &rows, scalar);
    }
}
