Feature: Review requests and reviewed PRs above the Inbox
  As someone who reviews other people's pull requests and has their own reviewed
  I want both listed above my Inbox with how long each has waited on me
  So the oldest one doesn't sit forgotten in GitHub's notifications

  Background:
    Given the app is connected to a runner with the demo threads

  @sidebar.reviews @review-requests
  Scenario: The PRs waiting on me are listed, longest waiting first
    Then the review requests list "Fewer approvals when a fork brings in a release" then "Pricing page copy"
    And the review request "Fewer approvals when a fork brings in a release" reads "acme/app #72 · ianmacartney" and has waited "3d"
    And the review request "Pricing page copy" reads "acme/site #9 · ian" and has waited "2h"

  @sidebar.reviews @review-requests
  Scenario: One waiting more than two days is marked late
    Then the review request "Fewer approvals when a fork brings in a release" is late
    And the review request "Pricing page copy" isn't late

  @sidebar.reviews @review-requests
  Scenario: The heading folds the requests away
    When I click the review requests heading
    Then the review requests are folded
    When I click the review requests heading
    Then the review requests aren't folded

  @sidebar.reviews @review-requests
  Scenario: Clicking a request opens its PR beside the thread
    Given I open the thread "Make uploads resume after a crash"
    When I click the review request "Fewer approvals when a fork brings in a release"
    Then the pane shows the PR "Fewer approvals when a fork brings in a release"

  @sidebar.reviews @review-requests
  Scenario: My own PRs with a review are listed with the verdict, longest waiting first
    Then my reviewed PRs list "Resume uploads after a crash" then "Shorter retry backoff"
    And my reviewed PR "Resume uploads after a crash" reads "acme/app #60 · Changes requested by ian" and has waited "1d"
    And my reviewed PR "Shorter retry backoff" reads "acme/app #66 · Approved by ann, bob" and has waited "4h"

  @sidebar.reviews
  Scenario: With nothing waiting on me there is no section
    Then there are no review requests
    And there are no reviewed PRs of mine
