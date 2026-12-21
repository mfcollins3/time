# Naked Time for Apple platforms

1. [About](#about)
1. [Requirements](#requirements)
1. [Recommended tools](#recommended-tools)
1. [Getting the source code](#getting-the-source-code)
1. [Generating the Xcode workspace](#generating-the-xcode-workspace)
1. [Configuring Firebase](#configuring-firebase)
1. [Building and running](#building-and-running)
1. [Running tests](#running-tests)
1. [Project layout](#project-layout)
1. [Continuous integration](#continuous-integration)

## About

This directory contains the Naked Time application for iPhone and iPad. Naked
Time helps you plan your day and track the time you spend on important work
using the
[Pomodoro Technique](https://en.wikipedia.org/wiki/Pomodoro_Technique).

The app is built with SwiftUI and SwiftData, and includes:

* an Apple Watch app that runs Pomodoros on the watch and sends them to the
  iPhone;
* widgets and a Live Activity for the running Pomodoro;
* App Intents, so that you can
  [use Siri and Shortcuts](https://mfcollins3.github.io/time/guides/siri-and-shortcuts/)
  to work with Pomodoros.

See the [repository README](../../README.md) for more about Naked Time.

## Requirements

* A Mac running a version of macOS that supports Xcode 27.3.
* [Xcode](https://developer.apple.com/xcode/) 27.3, with the iOS 27.3 simulator
  runtime and a watchOS simulator runtime (27.0 or later). The app targets
  iOS 27.3 and the watch app targets watchOS 27.0. Download runtimes in
  **Xcode > Settings > Components**.
* [Git](https://git-scm.com).
* [Tuist](https://tuist.dev) 4.218.4. The version is pinned in
  [`.mise.toml`](../../.mise.toml) at the root of the repository.
* [mise](https://mise.jdx.dev) (recommended) to install the pinned version of
  Tuist. You can install Tuist another way, but use the same version.

These are only needed for some tasks:

* An [Apple Developer](https://developer.apple.com) account, to run Naked Time
  on a physical device.
* Ruby 3.4 and [Bundler](https://bundler.io), to run
  [Fastlane](https://fastlane.tools) for App Store Connect tasks.

## Recommended tools

[Xcodes.app](https://www.xcodes.app/) installs and manages multiple versions of
Xcode on one Mac, so that you can keep the version that Naked Time needs next to
other releases and betas. After installing Xcode 27.3, make it the active
version in Xcodes, or select it from a terminal:

```sh
sudo xcode-select -s /Applications/Xcode-27.3.0.app
xcodebuild -version
```

The name of the application depends on how Xcode was installed, so change the
path to match your computer.

## Getting the source code

Clone the repository with the [GitHub CLI](https://cli.github.com) or with Git,
and then install Tuist. Run `mise install` from the root of the repository:

```sh
gh repo clone mfcollins3/time time/main
cd time/main
mise trust
mise install
cd src/apple
```

The commands in the rest of this document are run from `src/apple`. They expect
mise to be [activated](https://mise.jdx.dev/getting-started.html) in your shell.
If it is not, prefix the `tuist` commands with `mise exec --`.

## Generating the Xcode workspace

The Xcode workspace and projects are not stored in the repository.
[Tuist](https://tuist.dev) generates them from the Swift manifest files. First,
install the Swift package dependencies listed in
[`Tuist/Package.swift`](Tuist/Package.swift):

```sh
tuist install
```

Then generate the workspace:

```sh
tuist generate
```

This creates `Time.xcworkspace` and opens it in Xcode. Add `--no-open` to
generate the workspace without opening it. Always open
`src/apple/Time.xcworkspace`, and not the individual project files.

Run `tuist generate` again after you change `Workspace.swift`, `Tuist.swift`,
`Projects/App/Project.swift`, or `Tuist/Package.swift`, and after you add or
remove source files. If you add, update, or remove a dependency, run
`tuist install` first. Do not edit the project settings in Xcode, because the
next `tuist generate` replaces them.

The build number is `1` for local builds. To use another build number, set
`TUIST_BUILD_NUMBER`:

```sh
TUIST_BUILD_NUMBER=42 tuist generate
```

## Configuring Firebase

This step is optional. Naked Time uses Firebase for Analytics and Crashlytics.
The configuration file, `GoogleService-Info.plist`, is not stored in the
repository. Without it, the app builds and runs with Firebase turned off and
logs a warning.

To turn on Firebase:

1. Open the [Firebase console](https://console.firebase.google.com) and go to
   **Project settings**.
1. Download `GoogleService-Info.plist` for the iOS app `software.naked.time`.
1. Save it as `Projects/App/Time/Resources/GoogleService-Info.plist`.
1. Run `tuist generate`.

## Building and running

### From Xcode

1. Open `Time.xcworkspace`.
1. Select the **Time** scheme.
1. Select an iPhone or iPad simulator, such as **iPhone 18 Pro**.
1. Press **⌘R** to build and run Naked Time.

The first time that you build, Xcode asks whether to trust the SwiftLint build
tool plugin. Select **Trust & Enable**. Lint errors fail the build.

### On an iPhone or iPad

1. Connect the device to your Mac.
1. Turn on **Developer Mode** on the device, in
   **Settings > Privacy & Security**.
1. Select the device as the run destination, and then press **⌘R**.

Signing is automatic and uses the Naked Time development team (`NZXG7K5N83`).
If you are not a member of that team, set your own team and unique bundle
identifiers in `Projects/App/Project.swift`, and then run `tuist generate`. Do
not commit those changes.

### On Apple Watch

Select the **TimeWatch** scheme and an Apple Watch simulator that is paired with
an iPhone simulator, and then press **⌘R**.

### From the command line

To build the app for a simulator without opening Xcode:

```sh
xcodebuild build \
  -workspace Time.xcworkspace \
  -scheme Time \
  -destination 'platform=iOS Simulator,name=iPhone 18 Pro' \
  -skipPackagePluginValidation
```

`-skipPackagePluginValidation` trusts the SwiftLint plugin, which `xcodebuild`
cannot prompt you to do.

## Running tests

To run the app's unit tests, press **⌘U** in Xcode with the **Time** scheme
selected, or run:

```sh
xcodebuild test \
  -workspace Time.xcworkspace \
  -scheme Time \
  -destination 'platform=iOS Simulator,name=iPhone 18 Pro' \
  -skipPackagePluginValidation
```

The shared `TimeShare` Swift package has its own tests. Tuist writes a
`TimeShare.xcodeproj` into the package directory that `xcodebuild` uses instead
of `Package.swift`, so run these tests before `tuist generate`, or delete the
generated project and `Derived` directory first:

```sh
cd Packages/TimeShare
rm -rf TimeShare.xcodeproj Derived
xcodebuild test \
  -scheme TimeShare \
  -destination 'platform=iOS Simulator,name=iPhone 18 Pro' \
  -skipPackagePluginValidation
```

Run `tuist generate` again afterwards.

## Project layout

```plain
apple/
|-- ci/                          Export options used to deliver builds
|-- fastlane/                    Fastlane lanes for App Store Connect
|-- Packages/
|   |-- TimeShare/               Model and storage code shared by all targets
|-- Projects/
|   |-- App/
|   |   |-- Time/                iPhone and iPad app
|   |   |-- TimeTests/           Unit tests for the app
|   |   |-- TimeWatch/           Apple Watch app
|   |   |-- TimeWidgetExtension/ Widgets and Live Activity
|   |   |-- Project.swift        Tuist project manifest
|-- Tuist/
|   |-- Package.swift            Swift package dependencies
|-- Tuist.swift                  Tuist configuration
|-- Workspace.swift              Tuist workspace manifest
```

## Continuous integration

[`ios.yml`](../../.github/workflows/ios.yml) builds pull requests that change
the app, and delivers a build to TestFlight when changes are merged to `main`.
The steps are in
[`ios-build.yml`](../../.github/workflows/ios-build.yml). The app's unit tests
do not yet run in CI, so run them on your computer before you open a pull
request.
