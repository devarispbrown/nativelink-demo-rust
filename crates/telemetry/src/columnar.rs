//! Columnar export of telemetry for offline analysis: frames become an Arrow
//! record batch (one row per frame) and are written as an Arrow IPC stream.

use crate::TelemetryFrame;
use arrow::array::{Array, Float64Array, UInt32Array, UInt64Array};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::error::ArrowError;
use arrow::ipc::reader::StreamReader;
use arrow::ipc::writer::StreamWriter;
use arrow::record_batch::RecordBatch;
use std::sync::Arc;

pub fn schema() -> Schema {
    Schema::new(vec![
        Field::new("timestamp_us", DataType::UInt64, false),
        Field::new("x", DataType::Float64, true),
        Field::new("y", DataType::Float64, true),
        Field::new("theta", DataType::Float64, true),
        Field::new("joint_count", DataType::UInt32, false),
    ])
}

/// One row per frame. Frames without a pose get nulls for x, y, theta.
pub fn to_record_batch(frames: &[TelemetryFrame]) -> Result<RecordBatch, ArrowError> {
    let ts = UInt64Array::from_iter_values(frames.iter().map(|f| f.timestamp_us));
    let x = Float64Array::from_iter(frames.iter().map(|f| f.pose.as_ref().map(|p| p.x)));
    let y = Float64Array::from_iter(frames.iter().map(|f| f.pose.as_ref().map(|p| p.y)));
    let theta = Float64Array::from_iter(frames.iter().map(|f| f.pose.as_ref().map(|p| p.theta)));
    let joints = UInt32Array::from_iter_values(frames.iter().map(|f| f.joints.len() as u32));
    RecordBatch::try_new(
        Arc::new(schema()),
        vec![Arc::new(ts), Arc::new(x), Arc::new(y), Arc::new(theta), Arc::new(joints)],
    )
}

/// Arrow IPC stream bytes for the frames.
pub fn to_ipc(frames: &[TelemetryFrame]) -> Result<Vec<u8>, ArrowError> {
    let batch = to_record_batch(frames)?;
    let mut out = Vec::new();
    {
        let mut writer = StreamWriter::try_new(&mut out, &batch.schema())?;
        writer.write(&batch)?;
        writer.finish()?;
    }
    Ok(out)
}

/// Reads an IPC stream back and returns the total row count.
pub fn ipc_row_count(bytes: &[u8]) -> Result<usize, ArrowError> {
    let reader = StreamReader::try_new(std::io::Cursor::new(bytes), None)?;
    let mut rows = 0;
    for batch in reader {
        rows += batch?.num_rows();
    }
    Ok(rows)
}

/// Mean speed in units per second between consecutive posed frames.
pub fn mean_speed(batch: &RecordBatch) -> Option<f64> {
    let ts = batch.column(0).as_any().downcast_ref::<UInt64Array>()?;
    let x = batch.column(1).as_any().downcast_ref::<Float64Array>()?;
    let y = batch.column(2).as_any().downcast_ref::<Float64Array>()?;
    let mut distance = 0.0;
    let mut seconds = 0.0;
    for i in 1..batch.num_rows() {
        if x.is_null(i) || x.is_null(i - 1) {
            continue;
        }
        distance += ((x.value(i) - x.value(i - 1)).powi(2) + (y.value(i) - y.value(i - 1)).powi(2)).sqrt();
        seconds += (ts.value(i) - ts.value(i - 1)) as f64 / 1e6;
    }
    (seconds > 0.0).then(|| distance / seconds)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pose;

    fn frames() -> Vec<TelemetryFrame> {
        (0..10)
            .map(|i| TelemetryFrame {
                timestamp_us: i * 100_000,
                pose: Some(Pose { x: i as f64 * 0.5, y: 0.0, theta: 0.0 }),
                joints: vec![],
            })
            .collect()
    }

    #[test]
    fn ipc_round_trip_keeps_rows() {
        let bytes = to_ipc(&frames()).unwrap();
        assert_eq!(ipc_row_count(&bytes).unwrap(), 10);
    }

    #[test]
    fn mean_speed_of_constant_motion() {
        let batch = to_record_batch(&frames()).unwrap();
        assert!((mean_speed(&batch).unwrap() - 5.0).abs() < 1e-9);
    }

    #[test]
    fn missing_pose_becomes_null() {
        let mut f = frames();
        f[3].pose = None;
        let batch = to_record_batch(&f).unwrap();
        assert!(batch.column(1).is_null(3));
    }
}
