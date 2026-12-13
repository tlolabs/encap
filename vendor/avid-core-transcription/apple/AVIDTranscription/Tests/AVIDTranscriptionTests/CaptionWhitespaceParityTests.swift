import XCTest
@testable import AVIDTranscription

final class CaptionWhitespaceParityTests: XCTestCase {
    func testUntimedWhitespaceInAnEmptySegmentDoesNotBlockCaptions() throws {
        let source = try Transcript(
            segments: [
                TranscriptSegment(text: " \n", words: [TranscriptWord(text: " \t")]),
                TranscriptSegment(text: "Ready.", words: [
                    TranscriptWord(text: "Ready.", startSeconds: 1, endSeconds: 1.5)
                ])
            ],
            language: "en",
            provenance: TranscriptProvenance(engineID: "test", modelID: "fixture")
        )
        XCTAssertTrue(source.hasCompleteWordTiming)
        let cues = try CaptionBuilder.cues(from: source)
        XCTAssertEqual(cues.map(\.text), ["Ready."])
        XCTAssertEqual(cues.map(\.startSeconds), [1])
        XCTAssertEqual(cues.map(\.endSeconds), [1.5])
        XCTAssertEqual(cues.first?.words.count, 1)
    }

    func testUntimedWhitespaceInAVisibleSegmentDoesNotBlockCaptions() throws {
        let source = try Transcript(
            segments: [TranscriptSegment(text: "Hello there.", words: [
                TranscriptWord(text: "Hello", startSeconds: 0, endSeconds: 0.3),
                TranscriptWord(text: " \t"),
                TranscriptWord(text: "there.", startSeconds: 0.3, endSeconds: 0.6)
            ])],
            provenance: TranscriptProvenance(engineID: "test", modelID: "fixture")
        )
        XCTAssertTrue(source.hasCompleteWordTiming)
        let cues = try CaptionBuilder.cues(from: source)
        XCTAssertEqual(cues.map(\.text), ["Hello there."])
        XCTAssertEqual(cues.first?.words.map(\.text), ["Hello", "there."])
    }

    func testUntimedVisibleWordStillRequiresExplicitAlignment() throws {
        for segmentText in ["Visible", " \n"] {
            let source = try Transcript(
                segments: [TranscriptSegment(text: segmentText, words: [TranscriptWord(text: "Visible")])],
                provenance: TranscriptProvenance(engineID: "test", modelID: "fixture")
            )
            XCTAssertFalse(source.hasCompleteWordTiming)
            XCTAssertThrowsError(try CaptionBuilder.cues(from: source)) { error in
                XCTAssertEqual(error as? TranscriptionError, .missingWordTiming)
            }
        }
    }

    func testVisibleSegmentNeedsATimedVisibleWord() throws {
        let source = try Transcript(
            segments: [TranscriptSegment(text: "Visible", words: [
                TranscriptWord(text: " ", startSeconds: 0, endSeconds: 0.3)
            ])],
            provenance: TranscriptProvenance(engineID: "test", modelID: "fixture")
        )
        XCTAssertFalse(source.hasCompleteWordTiming)
        XCTAssertThrowsError(try CaptionBuilder.cues(from: source)) { error in
            XCTAssertEqual(error as? TranscriptionError, .missingWordTiming)
        }
    }
}
