# frozen_string_literal: true

require 'minitest/assertions'
require 'rlearning_ruby'

module ScenarioAssertions
  include Minitest::Assertions

  attr_accessor :assertions
end

World(ScenarioAssertions)

Before { self.assertions = 0 }
