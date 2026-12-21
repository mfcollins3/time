---
status: "proposed"
date: 2026-12-20
decision-makers: Michael Collins
---

# Expose Pomodoros to Siri's model with tool intents and require iOS 27.3

## Context and Problem Statement

Siri could reach Naked Time only through the Clock schema intents and the App
Shortcut phrases (see [Expose Pomodoros to Siri and Shortcuts through App
Intents that adopt the Clock schemas](draft-expose-pomodoros-through-app-intents.md)),
and the history of finished Pomodoros was invisible to Siri and Spotlight. The
Siri AI Developer Preview (iOS 27.3) lets Siri's model call any custom intent
as a tool, read the descriptions of entity properties, and show an entity as a
card. These APIs fail to build below 27.3: `ToolIntent` and the `@AppIntent(.tool)`
trait, the `description:` argument of `@Property`, and `CardSnippet` are 27.3
only. Should the app raise its deployment target to use them, and which
Pomodoro actions and data should Siri's model see?

## Decision Drivers

* A person should be able to ask for a standard Pomodoro, log one done earlier
  ("log a Pomodoro I did from 2 to 2:25"), and ask about finished ones.
* Siri's model reads the intent and entity metadata, so it has to be written
  for the model.
* Raising the minimum OS drops devices still on 27.0 to 27.2.
* Siri AI works only in development builds and internal TestFlight during the
  preview, and the API may change.
* Tool intents and generable entities are unavailable on watchOS.

## Considered Options

* Raise the iOS deployment target to 27.3 and adopt the tool APIs directly.
* Keep 27.0 and gate the tool conformances with `@available(iOS 27.3, *)`
  extensions.
* Do not adopt Siri AI yet.

## Decision Outcome

Chosen option: "Raise the iOS deployment target to 27.3 and adopt the tool
APIs directly", because the property descriptions cannot be gated on an
entity that also ships below 27.3 (a stored property cannot be marked
available later), and the app is not yet released, so no installed base is
dropped.

* The iOS app, the widget extension, and the unit tests target iOS 27.3. The
  watchOS app and the `TimeShare` package stay at 27.0, because they use none
  of these APIs. CI selects Xcode 27.3.
* `StartPomodoroIntent` (`@AppIntent(.tool)`) starts a standard Pomodoro, and
  the new `RecordPomodoroIntent` (`@AppIntent(.tool)`) records a finished one.
  Recording validates the times, rejects a Pomodoro that ends in the future,
  and returns an existing record for the same start and end, so a repeated
  request does not duplicate it. Both throw errors that tell the model what to
  ask for.
* `CreatePomodoroTimerIntent` and `CancelPomodoroIntent` stay schema-only.
  They adopt Clock schemas, a primary domain, where adding `.tool` is a build
  error and Siri already handles them.
* There is no search tool. Siri finds a Pomodoro through the Spotlight index
  of `PomodoroRecordEntity`. Every property of that entity has a `description:`
  and the entity has a `CardSnippet`. `OpenPomodoroRecordIntent` adopts
  `.system.open`, so tapping the card opens the Pomodoro.
* No app skill (`Skills.skillsbundle`) is added. Each tool works alone, and
  skills are for orchestrating several tools.

### Consequences

* Good, because Siri's model can start and record Pomodoros and answer
  questions about the history, with a card in the response.
* Good, because the same descriptions serve Shortcuts and Spotlight.
* Bad, because adding a tool makes the App Shortcut phrases unavailable to
  Siri. They still work in Spotlight, the Action button, and Shortcuts. The
  tools and the Clock schemas cover what the phrases did ("Start a Pomodoro in
  Naked Time"), but "Focus with Naked Time" and "Start Naked Time" now depend
  on the model choosing the Start Pomodoro tool.
* Bad, because the minimum iOS is 27.3 while Siri AI is a preview. External
  TestFlight and the App Store do not get Siri AI, and the API may change
  before release.
* Bad, because CI needs a runner image with Xcode 27.3.

### Confirmation

* `xcrun sirimetadataanalyzer` on the built `Time.app` reports the two tools
  and no findings.
* Unit tests cover `RecordPomodoroIntent` (recording, idempotence, invalid and
  future times) and the history query and entity.
* Test with Siri on a device with Apple Intelligence, from a development
  build, and add `SiriEvaluations` scenarios for tool choice and parameters.

## Pros and Cons of the Options

### Raise the iOS deployment target to 27.3 and adopt the tool APIs directly

* Good, because every 27.3 API is available with no availability checks.
* Good, because the entity's property descriptions need no second entity.
* Bad, because earlier 27.x releases cannot install the app.

### Keep 27.0 and gate the tool conformances

* Good, because the app still installs on 27.0 to 27.2.
* Bad, because property `description:` fails to build on an entity that ships
  below 27.3, so the entity would need a duplicate 27.3-only version or go
  without descriptions.
* Bad, because every new tool needs gating and `#if` for watchOS.

### Do not adopt Siri AI yet

* Good, because the preview API may still change.
* Bad, because Siri's model cannot start, record, or find Pomodoros.

## More Information

Revisit when Siri AI leaves the preview or if the minimum OS becomes a problem
for the first release. Related: [Expose Pomodoros to Siri and Shortcuts through
App Intents that adopt the Clock schemas](draft-expose-pomodoros-through-app-intents.md).
