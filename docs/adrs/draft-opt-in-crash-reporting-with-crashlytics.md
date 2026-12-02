---
status: "proposed"
date: 2026-12-01
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Collect crash reports with Firebase Crashlytics, opt-in only

## Context and Problem Statement

The iOS app already uses Firebase for opt-in usage analytics. Crashes on users'
devices are otherwise invisible to us. How should Naked Time capture and report
on-device crashes while respecting the same privacy stance as analytics?

## Decision Drivers

* Crash data must not be collected unless the user has opted in.
* The user must be able to change the choice in the app and in the Settings app.
* Crash reports must be symbolicated to be useful.
* The solution should reuse the Firebase SDK that the app already depends on.

## Considered Options

* Firebase Crashlytics, off by default, with its own opt-in
* Firebase Crashlytics, enabled by default with an opt-out
* Apple's crash reports in App Store Connect and Xcode Organizer only

## Decision Outcome

Chosen option: "Firebase Crashlytics, off by default, with its own opt-in",
because it gives real-time, symbolicated reports from TestFlight and the App
Store and keeps the user in control.

* **Off by default.** `FirebaseCrashlyticsCollectionEnabled` is `false` in
  `Info.plist`. `CrashReportingConsent.configure()` applies the stored choice
  after `FirebaseApp.configure()` and deletes unsent reports when the user has
  not opted in.
* **Separate consent.** The choice is stored in its own `UserDefaults` key
  (`crashReportingEnabled`), independent of analytics. A second one-time sheet
  asks for it, shown after the analytics sheet. Users who already answered the
  analytics prompt see only the new sheet.
* **Editable in two places.** The in-app settings and the Settings bundle share
  the `UserDefaults` key. `MainView` reacts to changes from either source.
  Opting out deletes unsent reports.
* **Symbols.** The `ios-build` workflow uploads the archive's dSYMs with
  Crashlytics' `upload-symbols` after archiving. Debug builds also produce
  dSYMs.

### Consequences

* Good, because no crash data leaves the device without consent.
* Good, because the pattern matches analytics, so both are easy to maintain.
* Bad, because few users opt in, so reports will under-represent crashes.
* Bad, because a change to the setting takes effect fully at the next launch,
  as Crashlytics applies it at start-up.
* Bad, because dSYMs from archives made outside CI are not uploaded
  automatically.

### Confirmation

`CrashReportingConsentTests` verify the default and the prompt rules. A manual
test with a forced crash confirms that nothing is sent when the setting is off
and that the report arrives, symbolicated, when it is on.

## Pros and Cons of the Options

### Firebase Crashlytics, off by default, with its own opt-in

* Good, because it respects consent and reuses the Firebase SDK.
* Good, because it reports in near real time with symbolicated stack traces.
* Bad, because opt-in lowers coverage.

### Firebase Crashlytics, enabled by default with an opt-out

* Good, because it captures nearly every crash.
* Bad, because it collects device data before the user has agreed, which
  conflicts with the analytics policy.

### Apple's crash reports only

* Good, because it needs no SDK and no extra consent.
* Bad, because reports are delayed, are only sent by users who share
  diagnostics with developers, and are less detailed.

## More Information

* Extends [Measure iOS app usage with Firebase Analytics, opt-in
  only](draft-opt-in-usage-analytics-with-firebase.md) by reusing its Firebase
  SDK and opt-in approach.
* Related: [Sign the iOS app automatically and derive the build number from CI](draft-sign-ios-app-automatically.md).
