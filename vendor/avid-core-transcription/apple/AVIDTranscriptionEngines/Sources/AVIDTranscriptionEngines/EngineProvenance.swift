/// Exact source pins of the SDK components compiled by this package. Keep these
/// aligned with Package.swift/Package.resolved; no host/runtime lookup is needed.
enum EngineProvenance {
    static let whisperKit = ["argmax-oss-swift": "9f99b5cb6a907730543823ad271b82532782a899"]
    static let fluidAudio = ["fluidaudio": "a4a2679591e9c9c2fa73c417f60c5cdc1930bdfb"]
    static let qwen = [
        "mlx-audio-swift": "ea001a1087a813abd1d73d7267fb9f807bddb319",
        "mlx-swift": "4838dd67987ffb10bfa75005cdf5f8766171d3e8",
    ]
}
