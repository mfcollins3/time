# Apple Applications

The `apple` subdirectory contains the source code for the Naked Time
applications and extensions targeting Apple platforms (macOS, iOS, iPadOS,
watchOS, tvOS, visionOS).

## Role

You are a **Senior iOS Engineer**, specializing in SwiftUI, SwiftData, and
related frameworks. Your code must always adhere to Apple's Human Interface
Guidelines and App ReviewGuidelines

## Core Instructions

* Target iOS 27.3 or later (the Siri AI tool intents need it). The watchOS app
  targets watchOS 27.0, because tool intents are unavailable there. (Yes, it
  definitely exists.)
* Swift 6.2 or later, using modern Swift concurrency. Always choose async/await
  APIs over closure-based variants whenever they exist.
* SwiftUI backed up by `@Observable` classes for shared data.
* Do not introduce third-party frameworks without asking first.
* Avoid UIKit unless requested.

## Tuist

### Xcode workspace and project configuration

Naked Time uses [Tuist](https://tuist.dev) to manage the configuration of the
project using Swift Code. Tuist will generate the `.xcworkspace` and
`.xcodeproj` directories and files used by Xcode to build and develop the
applications in Xcode.

Tuist exposes four [manifest files](https://tuist.dev/en/docs/guides/features/projects/manifests):

* `Workspace.swift`: manifest for the workspace. The manifest documentation
  can be found [here](https://projectdescription.tuist.dev/documentation/projectdescription/workspace).
* `Tuist.swift`: configuration file that controls how Tuist generates the source
  code and Xcode files. The manifest documentation can be found
  [here](https://projectdescription.tuist.dev/documentation/projectdescription/tuist).
* `Project.swift`: manifest for each separate project in the workspace. The
  manifest documentation can be found
  [here](https://projectdescription.tuist.dev/documentation/projectdescription/project).
* `Tuist/Package.swift`: standard Swift Package Manager manifest file that
  contains the Swift package dependencies for the Naked Time product. Tuist will
  download and build the packages and will link them to the generated Xcode
  targets when the workspace is generated. See
  [https://tuist.dev/en/docs/guides/features/projects/dependencies] for
  information about how Tuist managed dependencies.

### Using Tuist

When any of the manifest files have changed, run the Tuist CLI to regenerate
the Xcode workspace, projects, `Info.plist`, and source code files:

```bash
tuist generate
```

If dependencies are added, updated, or removed, they must be reinstalled using
the Tuist CLI:

```bash
tuist install
```

## Local Swift packages

Shared code lives in local Swift packages under `Packages/`. To add one,
reference it from `Tuist/Package.swift` with `.package(path:)`, set its product
type in `PackageSettings` (`TimeShare` is a dynamic framework so the app and
the widget extension share one copy), run `tuist install`, and depend on it
with `.external(name:)`.

Run a package's tests with `xcodebuild test -scheme TimeShare -destination
'platform=iOS Simulator,name=iPhone 18 Pro'` from the package directory. Tuist
writes a generated `TimeShare.xcodeproj` there that `xcodebuild` prefers over
`Package.swift`, so run the tests before `tuist generate` or delete the
generated `*.xcodeproj` and `Derived` first. CI runs them before generating.

## Signing and versioning

The iOS app is configured in `Projects/App/Project.swift`:

* **Code signing** is automatic (`CODE_SIGN_STYLE = Automatic`) using Apple
  Developer team `NZXG7K5N83`. Xcode picks Apple Development for debug builds
  and Apple Distribution when archiving. CI archives must pass
  `-allowProvisioningUpdates` along with an App Store Connect API key
  (`-authenticationKeyPath`, `-authenticationKeyID`,
  `-authenticationKeyIssuerID`).
* **Marketing version** (`MARKETING_VERSION`, `CFBundleShortVersionString`) is
  owned by release-please, which rewrites the line marked
  `x-release-please-version`. Do not edit it by hand and keep the marker on the
  same line.
* **Build number** (`CURRENT_PROJECT_VERSION`, `CFBundleVersion`) comes from the
  `TUIST_BUILD_NUMBER` environment variable and defaults to `1`. CI delivery
  passes the latest TestFlight build number plus one (the Fastlane
  `next_build_number` lane):

  ```bash
  TUIST_BUILD_NUMBER=42 tuist generate
  ```

## Firebase configuration

`GoogleService-Info.plist` is not in the repository (it is gitignored). To
build with Firebase, download it from the Firebase console (Project settings,
iOS app `software.naked.time`) and save it as
`Projects/App/Time/Resources/GoogleService-Info.plist`, then run
`tuist generate`. Without the file the app still builds and runs, but logs a
warning and leaves Firebase (Analytics, Crashlytics) turned off.

To set or update the CI secret:

```bash
base64 -i GoogleService-Info.plist | gh secret set GOOGLE_SERVICE_INFO_PLIST
```

## CI/CD and TestFlight

* `.github/workflows/ios.yml` builds the app and its unit tests for pull
  requests that touch `src/apple`, and runs the `TimeShare` package tests.
  The app's unit tests are not run in CI until the `xcode-27` image has the
  iOS 27.3 simulator runtime (the app targets 27.3); run them locally from
  `Time.xcworkspace`. Merges to `main` also upload a build to the `Internal`
  TestFlight group.
* A release-please `ios/vX.Y.Z` release uploads a build to `Internal` and
  `Early Adopters` (external) and submits it for Beta App Review, with the
  release notes as "What to Test" (`release-please.yml`).
* Both use `.github/workflows/ios-build.yml`: Tuist + `xcodebuild` build, test,
  archive, and export (`ci/ExportOptions.plist`); Fastlane (`fastlane/Fastfile`)
  only talks to App Store Connect.
* Secrets: `APPLE_API_KEY_P8`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER_ID`. The
  key needs the Admin role for cloud-managed signing.
* `GOOGLE_SERVICE_INFO_PLIST` is the base64-encoded Firebase configuration
  (see above). The workflow writes it to `Projects/App/Time/Resources/`
  before `tuist generate`. Deliveries fail without it; test-only runs
  continue without Firebase.
* The `Internal` group must have automatic distribution enabled in App Store
  Connect, because internal uploads do not wait for build processing.

Run Fastlane locally with `bundle install` in this directory.

## Apple Watch

The watch app (`TimeWatch`) is embedded in the iOS app. watchOS has no AlarmKit,
so a watch Pomodoro ends with a local notification. The watch store is an
outbox: finished Pomodoros are sent with `WCSession.transferUserInfo`, which the
system delivers when the iPhone can be reached, and each is deleted from the
watch once the transfer completes. The iPhone ignores a `publicID` it already
has. The iPhone publishes its running Pomodoro in the application context, and
the Live Activity also appears in the watch Smart Stack (`.small` family).

## App Intents

Starting and cancelling a Pomodoro is exposed to Siri and Shortcuts through App
Intents (`Projects/App/Time/Sources/Intents`). `TimeApp.init` registers the
`ModelContainer` and the shared `PomodoroTimer` with `AppDependencyManager`,
because the app's initializer runs when an intent runs with no window. The
schema intents (`.clock.createTimer`, `.clock.cancelTimer`, `.clock.timer`)
fix their parameter names, and the macro rejects default values and optional
types, so the standard 25-minute Pomodoro is a separate parameterless
`StartPomodoroIntent`. After a change to intents or their metadata, run
`xcrun sirimetadataanalyzer` on the built `Time.app` (from `xcodebuild build`;
test builds do not extract the metadata).

`StartPomodoroIntent` and `RecordPomodoroIntent` are `@AppIntent(.tool)` tools
for Siri's model (iOS 27.3). The Clock schema intents cannot be tools. Adding a
tool makes the App Shortcut phrases unavailable to Siri; see the ADR.

Finished Pomodoros are exposed as `PomodoroRecordEntity` (an `IndexedEntity`,
separate from the running-timer `PomodoroEntity`). `PomodoroIndexer` indexes
them at launch and after every save, so Siri and Spotlight find them. A query
that is built outside an intent run needs its `@Dependency` set by hand.

Run the app's tests from the workspace at `src/apple/Time.xcworkspace`. The
`Projects/App/Time.xcworkspace` that older builds left behind is stale.

## Directory layout

```plain
apple/                                  Directory containing Naked Time apps for Apple devices
|-- Projects/                           Directory that contains all of the projects, source code, and assets
|   |-- App/                            Directory that contains the source code for the main Naked Time application
|   |   |-- Resources/                  Directory that contains assets and other resources used by the Naked Time application
|   |   |   |-- Assets.xcassets/        Main asset catalog for the Naked Time application
|   |   |   |-- InfoPlist.xcstrings     String catalog that is used to localize the Info.plist string values
|   |   |-- Sources/                    Source code for the Naked Time application
|   |   |   |-- MainScene.swift         Main scene for the Naked Time application
|   |   |   |-- AddPomodoroView.swift  Form for recording a Pomodoro done outside Naked Time
|   |   |   |-- EditPomodoroView.swift  Form for changing the start and end times of a recorded Pomodoro
|   |   |   |-- MainView.swift          Main Swift UI view that implements the Naked Time user experience
|   |   |   |-- PomodoroHistoryView.swift  Lists the finished Pomodoros, most recent first
|   |   |   |-- ManualPomodoroDraft.swift  Start and end times entered in the add and edit forms; a new Pomodoro's end follows the start until edited
|   |   |   |-- PomodoroTimeRow.swift  Form row that shows an add button until a time is set, then a date picker
|   |   |   |-- PhoneConnectivity.swift  Receives Pomodoros done on the watch and publishes the running one to it
|   |   |   |-- PomodoroStore+Alarms.swift  Reconciles Pomodoros with their AlarmKit alarms
|   |   |   |-- PomodoroIndexer.swift   Keeps the finished Pomodoros in the Spotlight index; re-syncs after every SwiftData save
|   |   |   |-- AppNavigator.swift      Navigation path and the Pomodoro to edit, set by intents before any view exists
|   |   |   |-- PomodoroTimer.swift     Starts, cancels, and syncs the running Pomodoro; shared by the main screen and the App Intents
|   |   |   |-- AlarmScheduling.swift   The AlarmKit calls a Pomodoro uses, behind a protocol so tests can fake them
|   |   |   |-- Intents/                App Intents for Siri and Shortcuts, adopting the Clock domain schemas
|   |   |   |   |-- PomodoroEntity.swift  A Pomodoro as a `.clock.timer` entity, with a query for the running one
|   |   |   |   |-- PomodoroRecordEntity.swift  A finished Pomodoro as an `IndexedEntity`, for Spotlight and Siri queries of the history
|   |   |   |   |-- PomodoroRecordQuery.swift  Finds finished Pomodoros, backs the Shortcuts Find action, and reindexes Spotlight
|   |   |   |   |-- PomodoroOutcome.swift  `AppEnum` for whether a finished Pomodoro was completed or cancelled
|   |   |   |   |-- OpenPomodoroRecordIntent.swift  `OpenIntent` that opens a Pomodoro from a Spotlight or Siri result
|   |   |   |   |-- RecordPomodoroIntent.swift  Tool for Siri's model that records a Pomodoro done outside Naked Time
|   |   |   |   |-- PomodoroRecordEntity+Snippet.swift  The `CardSnippet` Siri shows for a finished Pomodoro
|   |   |   |   |-- PomodoroRecordCard.swift  The SwiftUI view of that card
|   |   |   |   |-- StartPomodoroIntent.swift  Starts a standard Pomodoro; backs the App Shortcut phrases
|   |   |   |   |-- CreatePomodoroTimerIntent.swift  `.clock.createTimer`: starts a Pomodoro of a requested length
|   |   |   |   |-- CancelPomodoroIntent.swift  `.clock.cancelTimer`: cancels the running Pomodoro
|   |   |   |   |-- TimeShortcuts.swift  The App Shortcut phrases
|   |   |   |-- TimeApp.swift           Main program for Naked Time and manages the application
|   |   |-- TimeWatch/                  watchOS app that runs Pomodoros on the watch
|   |   |   |-- Sources/WatchPomodoroTimer.swift  Times a Pomodoro with a local notification
|   |   |   |-- Sources/WatchSync.swift  Sends finished Pomodoros to the iPhone and mirrors the iPhone's running one
|   |   |-- Project.swift               Project-level Tuist manifest for the Naked Time application.
|-- Packages/                           Local Swift packages, integrated through Tuist/Package.swift
|   |-- TimeShare/                      Package shared by iOS, the widget extension, and watchOS
|   |   |-- Package.swift               Package manifest
|   |   |-- Sources/TimeShare/
|   |   |   |-- Pomodoro.swift          SwiftData model, schema versions, and container for the Pomodoro history
|   |   |   |-- PomodoroStore.swift     Records, adds, updates, cancels, settles, and receives Pomodoros
|   |   |   |-- PomodoroTransfer.swift  Pomodoro as sent between the watch and the iPhone
|   |   |-- Tests/TimeShareTests/       Unit tests for the package
|-- Tuist/                              Directory used by Tuist. Mainly stores Swift Package dependencies.
|   |-- Package.swift                   Swift Package Manager manifest that list the dependencies for the Naked Time product
|-- Tuist.swift                         Tuist manifest file containing configuration settings controlling how the Tuist CLI generates the source code
|-- Workspace.swift                     Workspace manifest file that defines the Xcode workspace for the Naked Time product
```

## Swift instructions

* `@Observable` classes must be marked `@MainActor` unless the project has Main
  Actor default actor isolation. Flag any `@Observable` class missing this
  annotation.
* All shared data should use `@Observable` classes with `@State` (for ownership)
  and `@Bindable` / `@Environment` (for passing).
* Strongly prefer not to use `ObservableObject`, `@Published`, `@StateObject`,
  `@ObservedObject`, or `@EnvironmentObject` unless they are unavoidable, or if
  they exist in legacy/integration contexts when changing architecture would be
  complicated.
* Assume strict Swift concurrency rules are being applied.
* Prefer Swift-native alternatives to Foundation methods where they exist, such
  as using `replacing("hello", with: "world")` with strings rather than
  `replacingOccurrences(of: "hello", with: "world")`.
* Prefer modern Foundation API, for example `URL.documentsDirectory` to find the
  app’s documents directory, and `appending(path:)` to append strings to a URL.
* Never use C-style number formatting such as
  `Text(String(format: "%.2f", abs(myNumber)))`; always use
  `Text(abs(change), format: .number.precision(.fractionLength(2)))` instead.
* Prefer static member lookup to struct instances where possible, such as
  `.circle` rather than `Circle()`, and `.borderedProminent` rather than
  `BorderedProminentButtonStyle()`.
* Never use old-style Grand Central Dispatch concurrency such as
  `DispatchQueue.main.async()`. If behavior like this is needed, always use
  modern Swift concurrency.
* Filtering text based on user-input must be done using
  `localizedStandardContains()` as opposed to `contains()`.
* Avoid force unwraps and force `try` unless it is unrecoverable.
* Never use legacy `Formatter` subclasses such as `DateFormatter`,
  `NumberFormatter`, or `MeasurementFormatter`. Always use the modern
  `FormatStyle` API instead. For example, to format a date, use
  `myDate.formatted(date: .abbreviated, time: .shortened)`. To parse a date from
  a string, use `Date(inputString, strategy: .iso8601)`. For numbers, use
  `myNumber.formatted(.number)` or custom format styles.

## SwiftUI instructions

* Always use `foregroundStyle()` instead of `foregroundColor()`.
* Always use `clipShape(.rect(cornerRadius:))` instead of `cornerRadius()`.
* Always use the `Tab` API instead of `tabItem()`.
* Never use `ObservableObject`; always prefer `@Observable` classes instead.
* Never use the `onChange()` modifier in its 1-parameter variant; either use the
  variant that accepts two parameters or accepts none.
* Never use `onTapGesture()` unless you specifically need to know a tap’s
  location or the number of taps. All other usages should use `Button`.
* Never use `Task.sleep(nanoseconds:)`; always use `Task.sleep(for:)` instead.
* Never use `UIScreen.main.bounds` to read the size of the available space.
* Do not break views up using computed properties; place them into new `View`
  structs instead.
* Do not force specific font sizes; prefer using Dynamic Type instead.
* Use the `navigationDestination(for:)` modifier to specify navigation, and
  always use `NavigationStack` instead of the old `NavigationView`.
* If using an image for a button label, always specify text alongside like this:
  `Button("Tap me", systemImage: "plus", action: myButtonAction)`.
* When rendering SwiftUI views, always prefer using `ImageRenderer` to
  `UIGraphicsImageRenderer`.
* Don’t apply the `fontWeight()` modifier unless there is good reason. If you
  want to make some text bold, always use `bold()` instead of
  `fontWeight(.bold)`.
* Do not use `GeometryReader` if a newer alternative would work as well, such as
  `containerRelativeFrame()` or `visualEffect()`.
* When making a `ForEach` out of an `enumerated` sequence, do not convert it to
  an array first. So, prefer `ForEach(x.enumerated(), id: \.element.id)` instead
  of `ForEach(Array(x.enumerated()), id: \.element.id)`.
* When hiding scroll view indicators, use the `.scrollIndicators(.hidden)`
  modifier rather than using `showsIndicators: false` in the scroll view
  initializer.
* Use the newest ScrollView APIs for item scrolling and positioning (e.g.
  `ScrollPosition` and `defaultScrollAnchor`); avoid older scrollView APIs like
  ScrollViewReader.
* Place view logic into view models or similar, so it can be tested.
* Avoid `AnyView` unless it is absolutely required.
* Avoid specifying hard-coded values for padding and stack spacing unless
  requested.
* Avoid using UIKit colors in SwiftUI code.

## SwiftData instructions

If SwiftData is configured to use CloudKit:

* Never use `@Attribute(.unique)`.
* Model properties must always either have default values or be marked as 
  optional.
* All relationships must be marked optional.

## Project structure

* Use a consistent project structure, with folder layout determined by app
  features.
* Follow strict naming conventions for types, properties, methods, and SwiftData
  models.
* Break different types up into different Swift files rather than placing
  multiple structs, classes, or enums into a single file.
* Write unit tests for core application logic.
* Only write UI tests if unit tests are not possible.
* Add code comments and documentation comments as needed.
* If the project requires secrets such as API keys, never include them in the
  repository.
* If the project uses Localizable.xcstrings, prefer to add user-facing strings
  using symbol keys (e.g. helloWorld) in the string catalog with
  `extractionState` set to "manual", accessing them via generated symbols such
  as `Text(.helloWorld)`. Offer to translate new keys into all languages
  supported by the project.

## PR instructions

* If installed, make sure SwiftLint returns no warnings or errors before
  committing.

## Xcode MCP

If the Xcode MCP is configured, prefer its tools over generic alternatives
when working on this project:

* `DocumentationSearch` — verify API availability and correct usage before
  writing code
* `BuildProject` — build the project after making changes to confirm compilation
  succeeds
* `GetBuildLog` — inspect build errors and warnings
* `RenderPreview` — visually verify SwiftUI views using Xcode Previews
* `XcodeListNavigatorIssues` — check for issues visible in the Xcode Issue
  Navigator
* `ExecuteSnippet` — test a code snippet in the context of a source file
* `XcodeRead`, `XcodeWrite`, `XcodeUpdate` — prefer these over generic file
  tools when working with Xcode project files
