// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import AppIntents
import SwiftUI

/// How a Pomodoro looks in Siri responses and conversations: a card with the
/// day and times it ran and how it ended, instead of the plain title.
extension PomodoroRecordEntity: SnippetRepresentableEntity {
    static var snippet: some EntitySnippetContent<PomodoroRecordEntity> {
        CardSnippet(supportedFamilies: [.standard]) { entity, _ in
            PomodoroRecordCard(entity: entity)
        }
    }
}
