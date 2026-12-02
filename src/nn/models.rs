// First: ᵃ
// Second: ᵇ
use candle_core::{Result, Tensor};
use candle_nn::{Embedding, VarBuilder, Linear, Module, embedding};

pub struct ConvolutionPipeline{
    pub convᵃ: candle_nn::Conv1d,
    pub convᵇ: candle_nn::Conv1d,
    pub layer_normᵃ: candle_nn::LayerNorm,
    pub layer_normᵇ: candle_nn::LayerNorm,
}


impl ConvolutionPipeline{
    pub fn new(
        channels: usize,
        kernel_size: usize,
        vs: candle_nn::VarBuilder
    ) -> Result<Self>{
        let conv_cfgᵃ = candle_nn::Conv1dConfig{
            padding: kernel_size/2,
            stride: 1,
            dilation: 1,
            groups: 1,
            cudnn_fwd_algo: None
        };
        let conv_cfgᵇ = candle_nn::Conv1dConfig{
            padding: kernel_size/2,
            stride: 1,
            dilation: 1,
            groups: 1,
            cudnn_fwd_algo: None
        };
        
        let convᵃ = candle_nn::conv1d(channels, channels, kernel_size, conv_cfgᵃ, vs.pp("convᵃ"))?;
        let convᵇ = candle_nn::conv1d(channels, channels, kernel_size, conv_cfgᵇ, vs.pp("convᵇ"))?;

        let layer_normᵃ = candle_nn::layer_norm(channels, 1e-5, vs.pp("layer_normᵃ"))?;
        let layer_normᵇ = candle_nn::layer_norm(channels, 1e-5, vs.pp("layer_normᵇ"))?;
        Ok(Self{convᵃ, convᵇ, layer_normᵃ, layer_normᵇ})
    }
}

impl Module for ConvolutionPipeline{
    fn forward(&self, xs: &candle_core::Tensor) -> Result<candle_core::Tensor> {
        let mut hidden = self.convᵃ.forward(&xs)?;
        hidden = hidden.transpose(1, 2)?;
        hidden = self.layer_normᵃ.forward(&hidden)?;
        hidden = hidden.transpose(1, 2)?;
        hidden = hidden.relu()?;

        hidden = self.convᵇ.forward(&hidden)?;
        hidden = hidden.transpose(1, 2)?;
        hidden = self.layer_normᵇ.forward(&hidden)?;
        hidden = hidden.transpose(1, 2)?;
        (hidden + xs)?.relu()
    }
}

pub struct TtsEncoder {
    embedding: Embedding,
    blocks: Vec<ConvolutionPipeline>,
    mel_projection: Linear
}

impl TtsEncoder {
    pub fn new(
        vocabulary_size: usize,
        embedding_dim: usize,
        mel_channels: usize,
        layers_num: usize,
        vs: candle_nn::VarBuilder
    ) -> candle_core::Result<Self> {
        let embedding = candle_nn::embedding(vocabulary_size, embedding_dim, vs.push_prefix("embedding"))?;
        let mut blocks = Vec::with_capacity(layers_num);
        for i in 0..layers_num{
            // kernel_size of 3 makes it for russian speech. This is enough for proper stressing and
            // also speedy, without any unnesesary allocations
            let block = ConvolutionPipeline::new(embedding_dim, 3, vs.push_prefix(&format!("block_{}", i)))?;
            blocks.push(block);
        }
        let mel_projection = candle_nn::linear(embedding_dim, mel_channels, vs.push_prefix("mel_projection"))?;
        Ok(Self{
            embedding,
            blocks,
            mel_projection
        })
    }
    pub fn forward(&self, text_tokens: &Tensor) -> candle_core::Result<Tensor>{
        let mut hidden = self.embedding.forward(text_tokens)?;
        hidden = hidden.transpose(1, 2)?;
        for block in &self.blocks{
            hidden = block.forward(&hidden)?;
        }
        hidden = hidden.transpose(1, 2)?;
        let mel_predictions = self.mel_projection.forward(&hidden)?;
        Ok(mel_predictions)
    }
}
