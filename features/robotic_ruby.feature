@robotic_ruby
Feature: Use RLearningRuby alongside RoboticRuby

  Scenario: Compute discounted returns from simulated height changes
    When I run the shared RoboticRuby and RLearningRuby script
    Then the script prints the discounted returns 2.75, 3.5, and 3.0
