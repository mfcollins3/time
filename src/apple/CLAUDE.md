# Apple Applications

The `apple` subdirectory contains the source code for the Naked Time
applications and extensions targeting Apple platforms (macOS, iOS, iPadOS,
watchOS, tvOS, visionOS).

## Xcode workspace and project configuration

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

## Using Tuist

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

* `.github/workflows/ios.yml` builds and runs the unit tests for pull requests
  that touch `src/apple`. Merges to `main` also upload a build to the
  `Internal` TestFlight group.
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
|   |   |   |-- TimeApp.swift           Main program for Naked Time and manages the application
|   |   |-- TimeShare/Sources/          Framework shared by iOS, the widget extension, and watchOS
|   |   |   |-- Pomodoro.swift          SwiftData model, schema versions, and container for the Pomodoro history
|   |   |   |-- PomodoroStore.swift     Records, adds, updates, cancels, settles, and receives Pomodoros
|   |   |   |-- PomodoroTransfer.swift  Pomodoro as sent between the watch and the iPhone
|   |   |-- TimeWatch/                  watchOS app that runs Pomodoros on the watch
|   |   |   |-- Sources/WatchPomodoroTimer.swift  Times a Pomodoro with a local notification
|   |   |   |-- Sources/WatchSync.swift  Sends finished Pomodoros to the iPhone and mirrors the iPhone's running one
|   |   |-- Project.swift               Project-level Tuist manifest for the Naked Time application.
|-- Tuist/                              Directory used by Tuist. Mainly stores Swift Package dependencies.
|   |-- Package.swift                   Swift Package Manager manifest that list the dependencies for the Naked Time product
|-- Tuist.swift                         Tuist manifest file containing configuration settings controlling how the Tuist CLI generates the source code
|-- Workspace.swift                     Workspace manifest file that defines the Xcode workspace for the Naked Time product
```
