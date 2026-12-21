import math
import os
import struct
import sys
from pathlib import Path
from pyspark.sql import SparkSession, functions as fn

out = Path(os.environ["REFERENCE_DIR"])
spark = (SparkSession.builder.master("local[2]").appName("log1p-7966")
         .config("spark.ui.enabled", "false").getOrCreate())
assert spark.version == sys.argv[1]
values = [
    None, -math.inf, -2., math.nextafter(-1., -math.inf), -1.,
    math.nextafter(-1., 0.), -0.91845703125, -0.5, -1e-20, -5e-324,
    -0., 0., 5e-324, 1e-20, 0.2, 0.6, 0.670311110015402, 1., 1.6, 1.7,
    2., 9., 13., sys.float_info.max, math.inf, math.nan, -math.nan, 1e-300
]
assert len(values) == 28
values.extend(i / 16384.0 for i in range(-16383, 49153))
assert len(values) == 65564
try:
    data = spark.createDataFrame([(v,) for v in values], "v double")
    for ansi, name in [("false", "spark_off"), ("true", "spark_on")]:
        spark.conf.set("spark.sql.ansi.enabled", ansi)
        rows = data.select("v", fn.log1p("v").alias("result")).collect()
        assert len(rows) == len(values)
        assert any(x == 0. and math.copysign(1., x) < 0 for x, _ in rows)
        assert any(x is None for x, _ in rows)
        with (out / (name + ".bin")).open("wb") as dst:
            for x, y in rows:
                if x is None:
                    assert y is None
                flag = 2 if x is None else int(y is not None)
                dst.write(struct.pack(">dBd", 0. if x is None else x, flag, 0. if y is None else y))
        print(f"Spark {spark.version} ANSI={ansi} rows={len(rows)}")
finally:
    spark.stop()
