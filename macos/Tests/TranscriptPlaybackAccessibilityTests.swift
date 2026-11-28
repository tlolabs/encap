import Foundation
import XCTest
@testable import EnCap

final class TranscriptPlaybackAccessibilityTests: XCTestCase {
    func testSpokenLabelsMatchTheVisibleRoundedTime() {
        let locale = Locale(identifier: "en_US")
        XCTAssertEqual(EnCapFormatters.spokenTimestamp(0, locale: locale), "0 seconds")
        XCTAssertEqual(EnCapFormatters.spokenTimestamp(59.5, locale: locale), "1 minute")
        XCTAssertEqual(EnCapFormatters.spokenTimestamp(65, locale: locale), "1 minute, 5 seconds")
        XCTAssertEqual(EnCapFormatters.spokenTimestamp(3600, locale: locale), "1 hour")
        XCTAssertEqual(EnCapFormatters.timestamp(59.5), "1:00")
        XCTAssertEqual(EnCapFormatters.timestamp(65), "1:05")
    }

    func testSpokenTimeUsesLocaleAndInvalidPositionsHaveNoTime() {
        let french = Locale(identifier: "fr_FR")
        XCTAssertTrue(EnCapFormatters.spokenTimestamp(2, locale: french)?.contains("secondes") == true)
        for seconds in [-1, .nan, .infinity, EnCapFormatters.maxSafeSeconds + 1] {
            XCTAssertNil(EnCapFormatters.spokenTimestamp(seconds, locale: french))
            XCTAssertEqual(EnCapFormatters.timestamp(seconds), "--:--")
        }
    }
}
