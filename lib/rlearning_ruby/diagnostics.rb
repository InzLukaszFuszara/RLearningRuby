# frozen_string_literal: true

require 'json'

module RLearningRuby
  module Diagnostics
    class CompatibilityError < StandardError; end

    def self.run(command)
      require 'neural_ruby'
      require 'rlearning_ruby'

      device = NeuralRuby::Device.vulkan
      verify(device)
      puts JSON.generate(report(command, device))
      0
    rescue LoadError, StandardError => e
      warn "rlearningruby: #{e.class}: #{e.message}"
      1
    end

    def self.verify(device)
      rewards = NeuralRuby.tensor([1, 2, 3], dtype: :f32, device: device)
      returns = RLearningRuby.discounted_tensor_returns(rewards, gamma: 0.5)
      unless returns.device == device && returns.dtype == :f32 && returns.to_a == [2.75, 3.5, 3.0]
        raise CompatibilityError, 'unexpected discounted returns or tensor metadata'
      end
      return if (rewards + rewards).to_a == [2.0, 4.0, 6.0]

      raise CompatibilityError, 'unexpected result from NeuralRuby tensor addition'
    end

    def self.report(command, device)
      data = {
        status: 'ok', mode: command, ruby: RUBY_VERSION, rlearningruby: RLearningRuby::VERSION,
        neuralruby: NeuralRuby::VERSION, device: device.name, vulkan_mode: device.mode
      }
      data[:benchmarks] = benchmarks(device) if command == 'benchmark'
      data
    end

    def self.benchmarks(device)
      rewards = Array.new(1_024, 1.0)
      tensor = NeuralRuby.tensor(rewards, dtype: :f32, device: device)
      {
        cpu_return: measure { RLearningRuby.discounted_returns(rewards, gamma: 0.99) },
        neuralruby_transfer_and_return: measure do
          RLearningRuby.discounted_tensor_returns(tensor, gamma: 0.99).to_a
        end
      }
    end

    def self.measure(&operation)
      3.times(&operation)
      samples = Array.new(21) do
        start = Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond)
        operation.call
        Process.clock_gettime(Process::CLOCK_MONOTONIC, :nanosecond) - start
      end
      { length: 1_024, median_ns: samples.sort.fetch(samples.length / 2), samples_ns: samples }
    end

    private_class_method :verify, :report, :benchmarks, :measure
  end
end
