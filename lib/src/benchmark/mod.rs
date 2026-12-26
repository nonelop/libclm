pub mod predicting;

#[derive(Default)]
pub struct BenchmarkResult {
    predictions: u32,
    pub correct_predictions: u32,
    pub top_1_weights: u32,
    pub top_5_weights: u32,
}

impl BenchmarkResult {
    fn record_prediction(&mut self, is_correct: bool) {
        self.predictions += 1;
        if is_correct {
            self.correct_predictions += 1;
        }
    }
    
    fn record_top_1_weight(&mut self) {
        self.predictions += 1;
        self.top_1_weights += 1;
    }
    
    fn record_top_5_weight(&mut self) {
        self.predictions += 1;
        self.top_5_weights += 1;
    }

    pub fn correct_percent(&self) -> f32 {
        (self.correct_predictions as f32 / self.predictions as f32) * 100.0
    }
    
    pub fn top_1_weights_percent(&self) -> f32 {
        (self.top_1_weights as f32 / self.predictions as f32) * 100.0
    }
    
    pub fn top_5_weights_percent(&self) -> f32 {
        (self.top_5_weights as f32 / self.predictions as f32) * 100.0
    }
}
