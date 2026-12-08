# frozen_string_literal: true

require 'robotic_ruby'
require 'rlearning_ruby'

world = RoboticRuby::World.new(:ideal, 10.0, 1.0)
height = world.state.fetch(:height_m)
rewards = [1.0, 2.0, 3.0].map do |velocity|
  next_height = world.step(velocity).fetch(:height_m)
  reward = next_height - height
  height = next_height
  reward
end
p RLearningRuby.discounted_returns(rewards, gamma: 0.5)
