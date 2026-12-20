// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import Foundation

/// A Pomodoro as it is sent between the watch and the iPhone. Every value is a
/// property-list type, as WatchConnectivity requires.
public struct PomodoroTransfer: Equatable, Sendable {
    /// The key under which the iPhone publishes its running Pomodoro in the
    /// application context.
    public static let runningKey = "running"

    /// The key of the acknowledgement that the iPhone sends once it has stored
    /// a Pomodoro. The watch keeps a Pomodoro until it sees this.
    private static let acknowledgedKey = "acknowledged"

    /// The user info that tells the watch that the Pomodoro was stored.
    public static func acknowledgement(of publicID: UUID) -> [String: Any] {
        [acknowledgedKey: publicID.uuidString]
    }

    /// The ID of the Pomodoro that an acknowledgement is for, or `nil` if
    /// `userInfo` is not an acknowledgement.
    public static func acknowledgedID(in userInfo: [String: Any]) -> UUID? {
        (userInfo[acknowledgedKey] as? String).flatMap(UUID.init(uuidString:))
    }

    public let publicID: UUID
    public let startTime: Date
    public let endTime: Date?
    public let isCancelled: Bool
    public let duration: TimeInterval

    public init(
        publicID: UUID,
        startTime: Date,
        endTime: Date? = nil,
        isCancelled: Bool = false,
        duration: TimeInterval = Pomodoro.defaultDuration
    ) {
        self.publicID = publicID
        self.startTime = startTime
        self.endTime = endTime
        self.isCancelled = isCancelled
        self.duration = duration
    }

    public init(_ pomodoro: Pomodoro) {
        self.init(
            publicID: pomodoro.publicID,
            startTime: pomodoro.startTime,
            endTime: pomodoro.endTime,
            isCancelled: pomodoro.isCancelled,
            duration: pomodoro.duration
        )
    }

    /// When the Pomodoro finishes if it is not cancelled.
    public var scheduledEndTime: Date { startTime.addingTimeInterval(duration) }

    /// The dictionary sent through WatchConnectivity.
    public var userInfo: [String: Any] {
        var info: [String: Any] = [
            "publicID": publicID.uuidString,
            "startTime": startTime,
            "isCancelled": isCancelled,
            "duration": duration
        ]
        if let endTime {
            info["endTime"] = endTime
        }
        return info
    }

    public init?(userInfo: [String: Any]) {
        guard
            let id = (userInfo["publicID"] as? String).flatMap(UUID.init(uuidString:)),
            let startTime = userInfo["startTime"] as? Date
        else {
            return nil
        }

        // A watch that predates custom durations does not send one.
        let duration = (userInfo["duration"] as? TimeInterval).flatMap { $0 > 0 ? $0 : nil }

        self.init(
            publicID: id,
            startTime: startTime,
            endTime: userInfo["endTime"] as? Date,
            isCancelled: userInfo["isCancelled"] as? Bool ?? false,
            duration: duration ?? Pomodoro.defaultDuration
        )
    }
}
