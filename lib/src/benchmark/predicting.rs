use super::BenchmarkResult;
use crate::data::*;

pub fn predicting_benchmark(exam_text: &str, model: &mut Model) -> BenchmarkResult {
    let mut result = BenchmarkResult::default();
    let exam_stream = TokensStream::from_text(exam_text, model.vocabulary());

    let mut gen_stream = TokensStream::default();
    for (i, token) in exam_stream.iter().enumerate() {
        gen_stream.push(*token);

        if let Some(reference) = exam_stream.get(i + 1) {
            let prediction = model.process(&mut gen_stream);

            result.record_prediction(prediction == *reference);

            let mut weights = model.prediction_weights_map(&gen_stream, None);
            let sorted = weights.sorted_to_less();
            let mut i = 0;
            for ((token_id, _), _) in sorted.iter().take(5) {
                if *token_id == *reference {
                    if i == 0 {
                        result.record_top_1_weight();
                    } else {
                        result.record_top_5_weight();
                    }
                }
                i += 1;
            }
        }
    }
    result
}
