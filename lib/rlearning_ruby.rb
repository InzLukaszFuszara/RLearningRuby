# frozen_string_literal: true

require_relative 'rlearning_ruby/version'
require 'rlearning_ruby/rlearning_ruby'

module RLearningRuby
  private_constant :Native

  def self.discounted_returns(rewards, gamma:)
    Native.discounted_returns(rewards, gamma)
  end
end
