//! Learned residual policy: a small MLP (candle) that adds a speed correction
//! on top of the PID output. Weights are fixed here; in a real stack they come
//! from training. Shapes: input [distance, heading_error] -> 8 hidden (tanh) -> 1.

use candle_core::{DType, Device, Module, Result, Tensor};
use candle_nn::Linear;

pub struct ResidualPolicy {
    hidden: Linear,
    output: Linear,
}

impl ResidualPolicy {
    /// Deterministic weights: a smooth function of the index, so the policy
    /// is reproducible without a weights file.
    pub fn new() -> Result<Self> {
        let dev = Device::Cpu;
        let w1: Vec<f32> = (0..16).map(|i| ((i as f32) * 0.37).sin() * 0.5).collect();
        let b1: Vec<f32> = (0..8).map(|i| ((i as f32) * 0.11).cos() * 0.1).collect();
        let w2: Vec<f32> = (0..8).map(|i| ((i as f32) * 0.53).sin() * 0.2).collect();
        let hidden = Linear::new(Tensor::from_vec(w1, (8, 2), &dev)?, Some(Tensor::from_vec(b1, 8, &dev)?));
        let output = Linear::new(Tensor::from_vec(w2, (1, 8), &dev)?, Some(Tensor::zeros(1, DType::F32, &dev)?));
        Ok(ResidualPolicy { hidden, output })
    }

    /// Speed correction for one observation.
    pub fn correction(&self, distance: f32, heading_error: f32) -> Result<f32> {
        let x = Tensor::from_vec(vec![distance, heading_error], (1, 2), &Device::Cpu)?;
        let h = self.hidden.forward(&x)?.tanh()?;
        let y = self.output.forward(&h)?;
        Ok(y.flatten_all()?.to_vec1::<f32>()?[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correction_is_bounded_and_deterministic() {
        let p = ResidualPolicy::new().unwrap();
        let a = p.correction(1.0, 0.2).unwrap();
        let b = ResidualPolicy::new().unwrap().correction(1.0, 0.2).unwrap();
        assert_eq!(a, b);
        // |output| <= sum(|w2|) because tanh is bounded by 1.
        assert!(a.abs() <= 1.6);
    }

    #[test]
    fn batch_shape_errors_are_reported() {
        let p = ResidualPolicy::new().unwrap();
        let bad = Tensor::zeros((1, 3), DType::F32, &Device::Cpu).unwrap();
        assert!(p.hidden.forward(&bad).is_err());
    }
}
