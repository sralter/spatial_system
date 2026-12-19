//! Lesson 006a probe: the filter expression forms DataFusion 56 offers a
//! TableProvider after its own simplification, and whether Inexact support keeps
//! an exact residual FilterExec. Uses the COPC recipe rows in a MemTable; no COPC
//! reading and no pruning. Expected counts are hand-derived from the recipe.

use spatial_core::tools::copc_fixture as recipe;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use datafusion::arrow::array::{Float64Array, UInt8Array};
use datafusion::arrow::datatypes::{DataType, Field, Schema, SchemaRef};
use datafusion::arrow::record_batch::RecordBatch;
use datafusion::catalog::{MemTable, Session, TableProvider};
use datafusion::error::Result;
use datafusion::logical_expr::{Expr, TableProviderFilterPushDown, TableType};
use datafusion::physical_plan::{ExecutionPlan, collect, displayable};
use datafusion::prelude::SessionContext;

#[derive(Debug)]
struct Probe {
    inner: MemTable,
    offered: Mutex<Vec<String>>,
    scanned: Mutex<Vec<String>>,
}

/// Compact structural rendering: shows casts and literal types explicitly.
fn shape(expr: &Expr) -> String {
    match expr {
        Expr::BinaryExpr(binary) => format!(
            "({} {} {})",
            shape(&binary.left),
            binary.op,
            shape(&binary.right)
        ),
        Expr::Column(column) => format!("col:{}", column.name),
        Expr::Literal(value, _) => format!("lit:{value:?}"),
        Expr::Cast(cast) => format!("cast({} as {})", shape(&cast.expr), cast.field.data_type()),
        Expr::TryCast(cast) => format!(
            "try_cast({} as {})",
            shape(&cast.expr),
            cast.field.data_type()
        ),
        Expr::Not(inner) => format!("not({})", shape(inner)),
        Expr::Between(between) => format!(
            "between(negated={} {} {} {})",
            between.negated,
            shape(&between.expr),
            shape(&between.low),
            shape(&between.high)
        ),
        other => format!("{}:{other}", other.variant_name()),
    }
}

impl TableProvider for Probe {
    fn schema(&self) -> SchemaRef {
        self.inner.schema()
    }

    fn table_type(&self) -> TableType {
        TableType::Base
    }

    fn supports_filters_pushdown(
        &self,
        filters: &[&Expr],
    ) -> Result<Vec<TableProviderFilterPushDown>> {
        let mut offered = self.offered.lock().expect("probe lock");
        offered.extend(filters.iter().map(|filter| shape(filter)));
        // Inexact for everything: observe forms; DataFusion must keep a residual.
        Ok(vec![TableProviderFilterPushDown::Inexact; filters.len()])
    }

    // Same boxed async-trait signature as LocalPointTable, without a new dependency.
    fn scan<'life0, 'life1, 'life2, 'life3, 'async_trait>(
        &'life0 self,
        state: &'life1 dyn Session,
        projection: Option<&'life2 [usize]>,
        filters: &'life3 [Expr],
        limit: Option<usize>,
    ) -> Pin<Box<dyn Future<Output = Result<Arc<dyn ExecutionPlan>>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        'life2: 'async_trait,
        'life3: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async move {
            // Confine the non-Send MutexGuard to a block that ends before the await.
            {
                let mut scanned = self.scanned.lock().expect("probe lock");
                scanned.extend(filters.iter().map(shape));
            }
            // The MemTable ignores the filters: every row reaches the residual.
            self.inner.scan(state, projection, &[], limit).await
        })
    }
}

fn table() -> Result<Probe> {
    let schema = Arc::new(Schema::new(vec![
        Field::new("x", DataType::Float64, false),
        Field::new("y", DataType::Float64, false),
        Field::new("z", DataType::Float64, false),
        Field::new("classification", DataType::UInt8, false),
    ]));
    let axis = |index: usize| {
        Arc::new(Float64Array::from_iter_values(
            recipe::POINTS.iter().map(|(_, xyz, _)| xyz[index]),
        ))
    };
    let batch = RecordBatch::try_new(
        Arc::clone(&schema),
        vec![
            axis(0),
            axis(1),
            axis(2),
            Arc::new(UInt8Array::from_iter_values(
                recipe::POINTS.iter().map(|(_, _, class)| *class),
            )),
        ],
    )?;
    Ok(Probe {
        inner: MemTable::try_new(schema, vec![vec![batch]])?,
        offered: Mutex::default(),
        scanned: Mutex::default(),
    })
}

/// WHERE clause and hand-derived row count; None means observe only.
const CASES: [(&str, Option<usize>); 14] = [
    ("x >= 1000 AND x <= 1005 AND y <= 2005", Some(4)),
    ("x BETWEEN 1000 AND 1005 AND y <= 2005", Some(4)),
    ("1005 >= x AND x >= 1000.0 AND y <= 2005", Some(4)),
    (
        "NOT (x < 1006) AND x <= 1008 AND y <= 2004 AND z <= 104",
        Some(1),
    ),
    ("x > 1000 AND x < 1005", Some(3)),
    ("x = 1002", Some(2)),
    ("x <= 1001 OR x >= 1015", Some(2)),
    ("classification = 6", Some(2)),
    ("x >= 1000 AND y <= 2005 AND classification = 2", Some(4)),
    ("x + 1 >= 1009", Some(6)),
    ("CAST(x AS INT) >= 1008", Some(6)),
    ("x >= 1.0e12", Some(0)),
    ("x >= CAST('NaN' AS DOUBLE)", None),
    ("x <= CAST('NaN' AS DOUBLE)", None),
];

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut ok = true;
    for (clause, expected) in CASES {
        let context = SessionContext::new();
        let probe = Arc::new(table()?);
        context.register_table("points", Arc::clone(&probe) as Arc<dyn TableProvider>)?;
        let frame = context
            .sql(&format!("SELECT * FROM points WHERE {clause}"))
            .await?;
        // Execute the plan just built: `DataFrame::collect` would plan (and scan) again.
        let task_ctx = Arc::new(frame.task_ctx());
        let plan = frame.create_physical_plan().await?;
        let residual = displayable(plan.as_ref())
            .indent(false)
            .to_string()
            .contains("FilterExec");
        let rows: usize = collect(plan, task_ctx)
            .await?
            .iter()
            .map(|b| b.num_rows())
            .sum();
        let verdict = match expected {
            Some(count) if count == rows => "PASS",
            Some(_) => {
                ok = false;
                "FAIL"
            }
            None => "OBSERVED",
        };
        ok &= residual;
        println!("WHERE {clause}");
        println!("  offered={:?}", probe.offered.lock().expect("probe lock"));
        println!(
            "  scan_filters={:?}",
            probe.scanned.lock().expect("probe lock")
        );
        println!("  residual_filter_exec={residual} rows={rows} expected={expected:?} {verdict}");
    }
    println!(
        "result={}",
        if ok {
            "all checks passed"
        } else {
            "checks failed"
        }
    );
    if !ok {
        std::process::exit(2);
    }
    Ok(())
}
