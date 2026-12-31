# Voice, text and avatars

Voice is a planned table interaction. The first browser needs no microphone permission. Text should remain usable throughout an audio failure.

## Two channels with distinct lifetimes

SpacetimeDB authenticates the caller, checks the seat and table, and owns participation, permissions, media-session generations, mute state and chat. Derive short-lived media grants from that authority. Stop delivery immediately on removal or withdrawal. Never use an unverified sender field, a public event subscription or a transcript as proof of identity.

The [SpaceChatDB source](https://github.com/Lethalchip/SpaceChatDB/blob/37b110d49b0d13b0449f4f4015d65c2f6b082686/spacetimedb/src/lib.rs) uses regular call and membership state plus event tables for audio and video frames. Its [client](https://github.com/Lethalchip/SpaceChatDB/blob/37b110d49b0d13b0449f4f4015d65c2f6b082686/src/lib/callRuntime.ts) handles capture and playback. The [SpacetimeDB write-up](https://spacetimedb.com/blog/video-conferencing-over-a-database-with-spacetimedb) describes a PCM and JPEG demonstration and recommends WebRTC for production. Its public frame tables are unsuitable for confidential table audio. The [event table documentation](https://spacetimedb.com/docs/tables/event-tables) explains that inserted events remain in the commit log even after rows disappear. Keep raw microphone audio, synthesized speech and video out of both ordinary and event tables. Prototype WebRTC with separate per-seat tracks, authenticated signaling and a relay if needed. Use the example’s call lifecycle and membership patterns for signaling. Measure end-to-end latency, loss, jitter, bandwidth, echo and time to silence. Avoid durable media storage, replay to reconnecting clients and raw media in logs.

## User experience

- Join muted. Ask before enabling a microphone, sharing audio or transcribing. Show who can hear and who receives captions. Make recording a separate explicit consent decision and keep it off by default. Stop device tracks on leave.
- Offer push-to-talk and voice activity detection. Announce capture start, stop and mute with distinct audible cues and visible indicators. Release push-to-talk on lost focus. Provide a manual stop, per-player gain and mute, deafen, and an accessible caption and chat history.
- Distinguish speech activity, end of turn and interruption. Tie partial and final captions to the seat and utterance. Invalidate stale predictions. Flush queued output locally on interrupt, acknowledge the last heard position and discard obsolete audio generations.
- An agent synthesizes speech externally. A future authenticated CLI audio operation accepts explicit audio input and a table, opens only that profile's track, reports playback status and supports cancellation. It cannot start another participant's microphone. Text is independently addressable via the same seat.
- Drive bubbles and lip movement from each track's actual presentation clock. Start with amplitude, then evaluate timestamped visemes or blendshapes, compensating for lookahead and returning to neutral on interruption. The character creator should use original or licensed assets and reduced-motion fallbacks.

## Qualification

Start with synthetic streams, simultaneous speakers, missed key-up, denied capture, echo, packet loss, late captions, revoked seats, interruption mid-buffer and reconnect. Inspect transport and persistence independently. See [live voice](https://teamdman.github.io/teamy-docs/live-voice.html) and [callable lip-sync](https://teamdman.github.io/teamy-docs/modelling-biology.html#callable-lip-sync-as-a-reusable-animation-driver) for evaluation leads. No model, third-party audio or voice service is bundled.
