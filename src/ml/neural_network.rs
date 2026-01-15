//! Neural Network Implementation
//!
//! Provides basic neural network functionality with various layer types and activation functions

use crate::custom_rand::random;
use std::collections::HashMap;

/// Activation function for neural network layers
#[derive(Debug, Clone, Copy)]
pub enum ActivationFunction {
    /// Sigmoid activation
    Sigmoid,
    /// Tanh activation
    Tanh,
    /// ReLU activation
    ReLU,
    /// Leaky ReLU activation
    LeakyReLU(f64),
    /// Linear activation (no transformation)
    Linear,
}

impl ActivationFunction {
    /// Apply activation function to input
    pub fn activate(&self, x: f64) -> f64 {
        match self {
            ActivationFunction::Sigmoid => 1.0 / (1.0 + (-x).exp()),
            ActivationFunction::Tanh => x.tanh(),
            ActivationFunction::ReLU => x.max(0.0),
            ActivationFunction::LeakyReLU(alpha) => {
                if x > 0.0 {
                    x
                } else {
                    alpha * x
                }
            }
            ActivationFunction::Linear => x,
        }
    }

    /// Apply derivative of activation function to input
    pub fn derivative(&self, x: f64) -> f64 {
        match self {
            ActivationFunction::Sigmoid => {
                let sig = self.activate(x);
                sig * (1.0 - sig)
            }
            ActivationFunction::Tanh => {
                let tanh_val = x.tanh();
                1.0 - tanh_val * tanh_val
            }
            ActivationFunction::ReLU => {
                if x > 0.0 {
                    1.0
                } else {
                    0.0
                }
            }
            ActivationFunction::LeakyReLU(alpha) => {
                if x > 0.0 {
                    1.0
                } else {
                    *alpha
                }
            }
            ActivationFunction::Linear => 1.0,
        }
    }
}

/// Neural network layer trait
pub trait Layer {
    /// Forward pass through the layer
    fn forward(&mut self, input: &[f64]) -> Vec<f64>;

    /// Backward pass to compute gradients
    fn backward(&mut self, input: &[f64], output_gradient: &[f64]) -> Vec<f64>;

    /// Update layer parameters
    fn update(&mut self, learning_rate: f64);

    /// Get number of output neurons
    fn output_size(&self) -> usize;

    /// Get layer parameters for saving/loading
    fn get_parameters(&self) -> Vec<f64>;

    /// Set layer parameters for saving/loading
    fn set_parameters(&mut self, parameters: &[f64]) -> Result<(), String>;
}

/// Dense (fully connected) layer
pub struct DenseLayer {
    /// Weight matrix
    weights: Vec<Vec<f64>>,
    /// Bias vector
    biases: Vec<f64>,
    /// Activation function
    activation: ActivationFunction,
    /// Last input (for backpropagation)
    last_input: Vec<f64>,
    /// Last output before activation (for backpropagation)
    last_pre_activation: Vec<f64>,
    /// Weight gradients
    weight_gradients: Vec<Vec<f64>>,
    /// Bias gradients
    bias_gradients: Vec<f64>,
}

impl DenseLayer {
    /// Create new dense layer
    pub fn new(input_size: usize, output_size: usize, activation: ActivationFunction) -> Self {
        let mut weights = Vec::new();
        let weight_gradients = Vec::new();

        // Initialize weights using Xavier initialization
        let scale = (2.0 / (input_size + output_size) as f64).sqrt();

        for _ in 0..output_size {
            let mut neuron_weights = Vec::new();
            let mut neuron_gradients = Vec::new();

            for _ in 0..input_size {
                let weight = (random::<f64>() - 0.5) * 2.0 * scale;
                neuron_weights.push(weight);
                neuron_gradients.push(0.0);
            }

            weights.push(neuron_weights);
            weight_gradients.push(neuron_gradients);
        }

        DenseLayer {
            weights,
            biases: vec![0.0; output_size],
            activation,
            last_input: Vec::new(),
            last_pre_activation: Vec::new(),
            weight_gradients,
            bias_gradients: vec![0.0; output_size],
        }
    }
}

impl Layer for DenseLayer {
    fn forward(&mut self, input: &[f64]) -> Vec<f64> {
        self.last_input = input.to_vec();

        let mut output = Vec::new();

        for (neuron_idx, neuron_weights) in self.weights.iter().enumerate() {
            let mut sum = self.biases[neuron_idx];

            for (input_idx, &weight) in neuron_weights.iter().enumerate() {
                sum += input[input_idx] * weight;
            }

            output.push(sum);
        }

        self.last_pre_activation = output.clone();

        // Apply activation function
        for value in output.iter_mut() {
            *value = self.activation.activate(*value);
        }

        output
    }

    fn backward(&mut self, _input: &[f64], output_gradient: &[f64]) -> Vec<f64> {
        // Compute gradient w.r.t. pre-activation
        let mut pre_activation_gradient = Vec::new();

        for (i, &grad) in output_gradient.iter().enumerate() {
            let pre_act = self.last_pre_activation[i];
            let activation_grad = self.activation.derivative(pre_act);
            pre_activation_gradient.push(grad * activation_grad);
        }

        // Compute gradients for weights and biases
        for (neuron_idx, &pre_act_grad) in pre_activation_gradient.iter().enumerate() {
            // Update bias gradient
            self.bias_gradients[neuron_idx] = pre_act_grad;

            // Update weight gradients
            for (input_idx, &input_val) in self.last_input.iter().enumerate() {
                self.weight_gradients[neuron_idx][input_idx] = pre_act_grad * input_val;
            }
        }

        // Compute gradient w.r.t. input
        let mut input_gradient = vec![0.0; self.last_input.len()];

        for (input_idx, _) in self.last_input.iter().enumerate() {
            let mut sum = 0.0;

            for (neuron_idx, &pre_act_grad) in pre_activation_gradient.iter().enumerate() {
                sum += pre_act_grad * self.weights[neuron_idx][input_idx];
            }

            input_gradient[input_idx] = sum;
        }

        input_gradient
    }

    fn update(&mut self, learning_rate: f64) {
        // Update weights
        for (neuron_idx, neuron_weights) in self.weights.iter_mut().enumerate() {
            for (weight_idx, weight) in neuron_weights.iter_mut().enumerate() {
                *weight -= learning_rate * self.weight_gradients[neuron_idx][weight_idx];
                self.weight_gradients[neuron_idx][weight_idx] = 0.0; // Reset gradient
            }
        }

        // Update biases
        for (bias_idx, bias) in self.biases.iter_mut().enumerate() {
            *bias -= learning_rate * self.bias_gradients[bias_idx];
            self.bias_gradients[bias_idx] = 0.0; // Reset gradient
        }
    }

    fn output_size(&self) -> usize {
        self.weights.len()
    }

    fn get_parameters(&self) -> Vec<f64> {
        let mut parameters = Vec::new();

        // Add weights
        for neuron_weights in &self.weights {
            parameters.extend_from_slice(neuron_weights);
        }

        // Add biases
        parameters.extend_from_slice(&self.biases);

        parameters
    }

    fn set_parameters(&mut self, parameters: &[f64]) -> Result<(), String> {
        let expected_params = self.weights.len() * self.weights[0].len() + self.biases.len();
        if parameters.len() != expected_params {
            return Err(format!(
                "Expected {} parameters, got {}",
                expected_params,
                parameters.len()
            ));
        }

        let mut param_idx = 0;

        // Set weights
        for neuron_weights in &mut self.weights {
            for weight in neuron_weights.iter_mut() {
                *weight = parameters[param_idx];
                param_idx += 1;
            }
        }

        // Set biases
        for bias in &mut self.biases {
            *bias = parameters[param_idx];
            param_idx += 1;
        }

        Ok(())
    }
}

/// Neural Network
pub struct NeuralNetwork {
    /// Network layers
    layers: Vec<Box<dyn Layer>>,
    /// Learning rate
    learning_rate: f64,
    /// Number of epochs for training
    epochs: usize,
    /// Batch size for training
    batch_size: usize,
    /// Loss history during training
    loss_history: Vec<f64>,
}

impl NeuralNetwork {
    /// Create new neural network
    pub fn new() -> Self {
        NeuralNetwork {
            layers: Vec::new(),
            learning_rate: 0.01,
            epochs: 100,
            batch_size: 32,
            loss_history: Vec::new(),
        }
    }

    /// Add a layer to the network
    pub fn add_layer(mut self, layer: Box<dyn Layer>) -> Self {
        self.layers.push(layer);
        self
    }

    /// Set learning rate
    pub fn with_learning_rate(mut self, learning_rate: f64) -> Self {
        self.learning_rate = learning_rate;
        self
    }

    /// Set number of epochs
    pub fn with_epochs(mut self, epochs: usize) -> Self {
        self.epochs = epochs;
        self
    }

    /// Set batch size
    pub fn with_batch_size(mut self, batch_size: usize) -> Self {
        self.batch_size = batch_size;
        self
    }

    /// Train the neural network
    pub fn fit(&mut self, X: &[Vec<f64>], y: &[Vec<f64>]) -> Result<(), String> {
        if X.is_empty() || y.is_empty() {
            return Err("Training data cannot be empty".to_string());
        }

        if X.len() != y.len() {
            return Err("X and y must have the same length".to_string());
        }

        if self.layers.is_empty() {
            return Err("Network has no layers".to_string());
        }

        self.loss_history.clear();

        for epoch in 0..self.epochs {
            let mut epoch_loss = 0.0;
            let mut batch_count = 0;

            // Process mini-batches
            for batch_start in (0..X.len()).step_by(self.batch_size) {
                let batch_end = (batch_start + self.batch_size).min(X.len());
                let batch_X = &X[batch_start..batch_end];
                let batch_y = &y[batch_start..batch_end];

                let batch_loss = self.train_batch(batch_X, batch_y)?;
                epoch_loss += batch_loss;
                batch_count += 1;
            }

            let avg_loss = epoch_loss / batch_count as f64;
            self.loss_history.push(avg_loss);

            if epoch % 10 == 0 {
                println!("Epoch {}/{} - Loss: {:.6}", epoch, self.epochs, avg_loss);
            }
        }

        Ok(())
    }

    /// Make predictions
    pub fn predict(&mut self, X: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
        if self.layers.is_empty() {
            return Err("Network has no layers".to_string());
        }

        let mut predictions = Vec::new();

        for input in X {
            let output = self.forward_pass(input)?;
            predictions.push(output);
        }

        Ok(predictions)
    }

    /// Get loss history
    pub fn loss_history(&self) -> &[f64] {
        &self.loss_history
    }

    /// Get number of parameters in the network
    pub fn n_parameters(&self) -> usize {
        self.layers
            .iter()
            .map(|layer| layer.get_parameters().len())
            .sum()
    }
}

impl NeuralNetwork {
    /// Train on a single mini-batch
    fn train_batch(&mut self, batch_X: &[Vec<f64>], batch_y: &[Vec<f64>]) -> Result<f64, String> {
        let mut batch_loss = 0.0;

        for (input, target) in batch_X.iter().zip(batch_y.iter()) {
            // Forward pass
            let output = self.forward_pass(input)?;

            // Compute loss (MSE)
            let loss = self.compute_mse_loss(&output, target);
            batch_loss += loss;

            // Backward pass
            self.backward_pass(input, &output, target)?;
        }

        // Update parameters
        for layer in &mut self.layers {
            layer.update(self.learning_rate);
        }

        Ok(batch_loss / batch_X.len() as f64)
    }

    /// Forward pass through the network
    fn forward_pass(&mut self, input: &[f64]) -> Result<Vec<f64>, String> {
        let mut current_output = input.to_vec();

        for layer in &mut self.layers {
            current_output = layer.forward(&current_output);
        }

        Ok(current_output)
    }

    /// Backward pass through the network
    fn backward_pass(
        &mut self,
        input: &[f64],
        output: &[f64],
        target: &[f64],
    ) -> Result<(), String> {
        // Compute output gradient (MSE derivative)
        let mut gradient = Vec::new();
        for (i, &out_val) in output.iter().enumerate() {
            let target_val = target[i];
            gradient.push(out_val - target_val); // d/dx (0.5 * (x - target)^2) = x - target
        }

        // Backpropagate through layers in reverse order
        let mut current_input = input;
        let mut layer_outputs = Vec::new();

        // Collect layer outputs for backpropagation
        for layer in &mut self.layers {
            let layer_output = layer.forward(current_input);
            layer_outputs.push(layer_output);
            current_input = &layer_outputs.last().unwrap();
        }

        // Backward pass
        for (layer_idx, layer) in self.layers.iter_mut().enumerate().rev() {
            let prev_input = if layer_idx == 0 {
                input
            } else {
                &layer_outputs[layer_idx - 1]
            };

            gradient = layer.backward(prev_input, &gradient);
        }

        Ok(())
    }

    /// Compute MSE loss
    fn compute_mse_loss(&self, output: &[f64], target: &[f64]) -> f64 {
        if output.len() != target.len() {
            return f64::INFINITY;
        }

        let mut sum = 0.0;
        for (i, &out_val) in output.iter().enumerate() {
            let target_val = target[i];
            sum += (out_val - target_val).powi(2);
        }

        sum / output.len() as f64
    }
}

/// Neural architecture specification for model configuration
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeuralArchitecture {
    /// Layer sizes in the network
    pub layer_sizes: Vec<usize>,
    /// Activation functions for each layer
    pub activations: Vec<ActivationFunction>,
    /// Whether to use dropout
    pub use_dropout: bool,
    /// Dropout rate if enabled
    pub dropout_rate: f64,
    /// Whether to use batch normalization
    pub use_batch_norm: bool,
    /// Learning rate for training
    pub learning_rate: f64,
    /// Weight decay for regularization
    pub weight_decay: f64,
    /// Optimizer type
    pub optimizer: OptimizerType,
}

impl Default for NeuralArchitecture {
    fn default() -> Self {
        Self {
            layer_sizes: vec![128, 64, 32, 10],
            activations: vec![ActivationFunction::ReLU; 3],
            use_dropout: false,
            dropout_rate: 0.5,
            use_batch_norm: false,
            learning_rate: 0.01,
            weight_decay: 0.0001,
            optimizer: OptimizerType::Adam,
        }
    }
}

impl NeuralArchitecture {
    /// Create a new architecture with specified layer sizes
    pub fn with_layers(layer_sizes: Vec<usize>) -> Self {
        let activations = vec![ActivationFunction::ReLU; layer_sizes.len().saturating_sub(1)];
        Self {
            layer_sizes,
            activations,
            ..Default::default()
        }
    }

    /// Get the number of layers
    pub fn num_layers(&self) -> usize {
        self.layer_sizes.len()
    }

    /// Validate the architecture
    pub fn validate(&self) -> Result<(), String> {
        if self.layer_sizes.is_empty() {
            return Err("Layer sizes cannot be empty".to_string());
        }
        if self.layer_sizes.iter().any(|&s| s == 0) {
            return Err("Layer sizes must be positive".to_string());
        }
        if self.activations.len() != self.layer_sizes.len().saturating_sub(1) {
            return Err(format!(
                "Expected {} activations for {} layers, got {}",
                self.layer_sizes.len().saturating_sub(1),
                self.layer_sizes.len(),
                self.activations.len()
            ));
        }
        Ok(())
    }
}

/// Optimizer type for training
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptimizerType {
    /// Stochastic Gradient Descent
    SGD,
    /// Adam optimizer
    Adam,
    /// RMSprop optimizer
    RMSprop,
    /// Adagrad optimizer
    Adagrad,
}

// Simple random number generation - using custom_rand instead
// mod rand {
//     use std::cell::Cell;
//     use std::time::{SystemTime, UNIX_EPOCH};
//
//     thread_local! {
//         static RNG_STATE: Cell<u64> = Cell::new({
//             SystemTime::now()
//                 .duration_since(UNIX_EPOCH)
//                 .unwrap()
//                 .as_nanos() as u64
//         });
//     }
//
//     pub fn random<T>() -> T
//     where
//         T: From<u64>,
//     {
//         RNG_STATE.with(|state| {
//             let mut current = state.get();
//             // Simple XorShift RNG
//             current ^= current << 13;
//             current ^= current >> 17;
//             current ^= current << 5;
//             state.set(current);
//             T::from(current)
//         })
//     }
// }
