# frozen_string_literal: true

Given('episode rewards of {int}, {int}, and {int}') do |first, second, third|
  @rewards = [first, second, third]
end

When('the script computes returns with discount {float}') do |gamma|
  @returns = RLearningRuby.discounted_returns(@rewards, gamma: gamma)
rescue ArgumentError => e
  @error = e
end

Then('the returns are {float}, {float}, and {float}') do |first, second, third|
  assert_nil @error
  assert_equal [first, second, third], @returns
end

Then('the script receives an ArgumentError') do
  assert_instance_of ArgumentError, @error
end
