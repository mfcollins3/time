---
status: "proposed"
date: 2026-12-01
decision-makers: Michael Collins
---

<!--
Copyright 2026 Michael F. Collins, III
Licensed under the Naked Time license. See LICENSE.md for details.
-->

# Measure iOS app usage with Firebase Analytics, opt-in only

## Context and Problem Statement

We cannot see which features of the iOS app people use, so we cannot tell
where to put our effort. Measuring usage means sending data about users'
activity to a third-party service. How should Naked Time measure usage while
respecting user privacy, and which service should receive the data?

## Decision Drivers

* No usage data may be collected unless the user has opted in.
* Data must never be used for advertising or cross-app tracking.
* The user must be able to change the choice in the app and in the Settings
  app.
* The service should be free at our scale and need little upkeep.
* The platform should also be able to provide crash reporting later.

## Considered Options

* Firebase Analytics, off by default, with an opt-in
* Firebase Analytics, enabled by default with an opt-out
* A privacy-focused analytics service, such as TelemetryDeck
* App Store Connect analytics only

## Decision Outcome

Chosen option: "Firebase Analytics, off by default, with an opt-in", because
it is free, the same SDK provides crash reporting (Crashlytics), and making it
opt-in keeps the user in control.

* **Analytics without the advertising identifier.** The app links
  `FirebaseAnalyticsCore`, not `FirebaseAnalytics`, so the code that reads the
  advertising identifier (IDFA) is not included. Naked Time does not use
  advertising.
* **Off by default.** In `Info.plist`, `FIREBASE_ANALYTICS_COLLECTION_ENABLED`
  is `false` and the ad settings (`GOOGLE_ANALYTICS_DEFAULT_ALLOW_AD_STORAGE`,
  `…_AD_PERSONALIZATION_SIGNALS`, `…_REGISTRATION_WITH_AD_NETWORK_ENABLED`)
  are off, so nothing is recorded before the stored choice is applied.
  `AnalyticsConsent.configure()` applies that choice right after
  `FirebaseApp.configure()`.
* **Asking for consent.** A one-time sheet (`AnalyticsPromptView`) asks for
  consent on first launch and links to the privacy policy. It cannot be
  swiped away, so the user has to choose. It is not shown if the user has
  already chosen in the Settings app.
* **Editable in two places.** The in-app settings and the Settings bundle
  share the `analyticsCollectionEnabled` `UserDefaults` key. `MainView` applies
  changes from either source. Opting out calls `resetAnalyticsData()`, which
  clears the analytics identifier and any events not yet sent.
* **Manual screen views.** `FirebaseAutomaticScreenReportingEnabled` is off,
  because SwiftUI hosts every screen in one view controller and automatic
  reporting would log duplicate, generic screens. Views use the
  `.analyticsScreen(name:class:)` modifier instead.
* **Linker flags.** The app links with `-ObjC`. Without it, the linker strips
  the Objective-C categories in GoogleUtilities, and Firebase crashes at
  launch.
* **Privacy manifest.** `PrivacyInfo.xcprivacy` declares no tracking, the
  analytics data types (product interaction and device ID, both not linked to
  the user), and the reason the app accesses `UserDefaults`.

### Consequences

* Good, because no usage data leaves the device without consent.
* Good, because the same pattern and SDK are reused for crash reporting.
* Good, because Firebase is free and needs no infrastructure to maintain.
* Bad, because few users opt in, so the data reflects only some users.
* Bad, because user data goes to Google, a dependency that some users and
  reviewers distrust.
* Bad, because the privacy manifest, App Store privacy labels, and privacy
  policy must be kept up to date whenever we log new data.
* Bad, because the Firebase SDK makes the app larger and slows clean builds.

### Confirmation

`AnalyticsConsentTests` check that collection is off by default and when the
first-launch prompt should be shown. To test by hand, use Firebase DebugView:
no events arrive while the setting is off, and screen views arrive once it is
on.

## Pros and Cons of the Options

### Firebase Analytics, off by default, with an opt-in

* Good, because it respects consent.
* Good, because it is free and the same SDK provides crash reporting.
* Bad, because opt-in collects much less data.

### Firebase Analytics, enabled by default with an opt-out

* Good, because it measures almost every user.
* Bad, because it collects data before the user has agreed.

### A privacy-focused analytics service, such as TelemetryDeck

* Good, because it is built to protect privacy and to send less data.
* Good, because the SDK is small.
* Bad, because the free tier is limited and higher usage costs money.
* Bad, because crash reporting would need a second vendor.

### App Store Connect analytics only

* Good, because it needs no SDK and no consent prompt.
* Bad, because it covers only installs, sessions, and retention. It cannot show
  which features are used.

## More Information

* Extended by [Collect crash reports with Firebase Crashlytics, opt-in
  only](draft-opt-in-crash-reporting-with-crashlytics.md).
