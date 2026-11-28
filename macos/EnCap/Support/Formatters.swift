import Foundation

enum EnCapFormatters {
    static let maxSafeSeconds: Double = 86_400.0 * 365.0

    private static func wholeTimestampSeconds(_ seconds: Double) -> Int? {
        guard seconds.isFinite, seconds >= 0, seconds <= maxSafeSeconds else { return nil }
        return Int(seconds.rounded())
    }

    static func spokenTimestamp(_ seconds: Double, locale: Locale) -> String? {
        guard let total = wholeTimestampSeconds(seconds) else { return nil }
        let style = Duration.UnitsFormatStyle(allowedUnits: [.hours, .minutes, .seconds], width: .wide)
            .locale(locale)
        return Duration.seconds(total).formatted(style)
    }

    static func timestamp(_ seconds: Double) -> String {
        guard let total = wholeTimestampSeconds(seconds) else { return "--:--" }
        let hours = total / 3600
        let minutes = (total % 3600) / 60
        let remainder = total % 60
        return hours > 0
            ? String(format: "%d:%02d:%02d", hours, minutes, remainder)
            : String(format: "%d:%02d", minutes, remainder)
    }
}

