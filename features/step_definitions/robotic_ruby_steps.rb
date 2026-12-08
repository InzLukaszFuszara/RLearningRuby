# frozen_string_literal: true

require 'open3'

When('I run the shared RoboticRuby and RLearningRuby script') do
  script = File.expand_path('../../examples/robotic_ruby_rewards.rb', __dir__)
  @robotic_output, @robotic_error, @robotic_status = Open3.capture3(RbConfig.ruby, script)
end

Then('the script prints the discounted returns {float}, {float}, and {float}') do |first, second, third|
  assert @robotic_status.success?, @robotic_error
  assert_equal [first, second, third].inspect, @robotic_output.strip
end
