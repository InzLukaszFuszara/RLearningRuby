Feature: Discounted returns from a Ruby script

  Scenario: Compute reward-to-go for a complete episode
    Given episode rewards of 1, 2, and 3
    When the script computes returns with discount 0.5
    Then the returns are 2.75, 3.5, and 3.0

  Scenario: Reject an invalid discount
    Given episode rewards of 1, 2, and 3
    When the script computes returns with discount 1.1
    Then the script receives an ArgumentError
