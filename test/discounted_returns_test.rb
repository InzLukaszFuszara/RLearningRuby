# frozen_string_literal: true

require 'minitest/autorun'
require 'rlearning_ruby'

class DiscountedReturnsTest < Minitest::Test
  def test_integer_rewards_and_keyword_discount
    rewards = [1, 2, 3].freeze
    assert_equal [2.75, 3.5, 3.0], RLearningRuby.discounted_returns(rewards, gamma: 0.5)
  end

  def test_empty_episode
    assert_empty RLearningRuby.discounted_returns([], gamma: 1.0)
  end

  def test_invalid_discount
    assert_raises(ArgumentError) { RLearningRuby.discounted_returns([1], gamma: 1.1) }
  end

  def test_invalid_reward
    assert_raises(ArgumentError) { RLearningRuby.discounted_returns([Float::NAN], gamma: 0.5) }
  end

  def test_overflow
    assert_raises(RangeError) { RLearningRuby.discounted_returns([Float::MAX, Float::MAX], gamma: 1.0) }
  end
end
