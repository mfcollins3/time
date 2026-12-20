// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

// watchOS has no AlarmKit; the watch times a Pomodoro with a notification.
#if canImport(AlarmKit)
import AlarmKit

public struct PomodoroMetadata: AlarmMetadata {
    public init() {}
}
#endif
