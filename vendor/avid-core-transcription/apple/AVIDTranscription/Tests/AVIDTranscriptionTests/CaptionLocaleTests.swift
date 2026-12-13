import XCTest
@testable import AVIDTranscription

final class CaptionLocaleTests: XCTestCase {
    func testThaiCaptionsUseTheSameSpacingForAppleAndBCP47LocaleIdentifiers() throws {
        for locale in ["th_TH", "th-TH", "TH_th", "th@calendar=buddhist"] {
            XCTAssertEqual(try captions(language: locale), ["สวัสดีครับ"], locale)
        }
    }

    func testNormallySpacedLanguagesKeepWordBoundaries() throws {
        XCTAssertEqual(try captions(language: "en_US", tokens: ["Hello", "there"]), ["Hello there"])
        XCTAssertEqual(try captions(language: nil, tokens: ["Hello", "there"]), ["Hello there"])
    }

    private func captions(
        language: String?, tokens: [String] = ["สวัสดี", "ครับ"]
    ) throws -> [String] {
        let segment = try TranscriptSegment(text: tokens.joined(), words: [
            TranscriptWord(text: tokens[0], startSeconds: 0, endSeconds: 0.2),
            TranscriptWord(text: tokens[1], startSeconds: 0.2, endSeconds: 0.4)
        ])
        let transcript = try Transcript(
            segments: [segment], language: language,
            provenance: TranscriptProvenance(engineID: "test", modelID: "fixture")
        )
        return try CaptionBuilder.cues(from: transcript).map(\.text)
    }
}
