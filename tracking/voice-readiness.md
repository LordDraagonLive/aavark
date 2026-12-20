# VoiceStudio readiness record

**Scope:** R32 voice preparation only. No profile is loaded, no microphone is opened, and no audio or credential is stored.

## Assumptions for this PR

- VoiceStudio is the only approved voice engine for the first activation; Pipecat/WebRTC evaluation is deferred.
- Bernard's existing authorised VoiceStudio clone remains the identity. Creating, cloning, exporting or replacing a voice is out of scope.
- Voice is opt-in and text remains the fallback. “Stop speaking” stops playback only; it does not cancel a task.
- A future activation will receive a profile ID and rights through local configuration outside Git. The ID, rights evidence and capability version will be recorded as redacted metadata only.
- Until those inputs exist, the voice path must remain disabled and no microphone, wake word, network voice call or paid service may start.

## Readiness checklist

- [x] R32 engine choice and identity boundary recorded.
- [x] Text fallback, playback stop and task-cancel separation recorded.
- [x] Credential/profile/sample exclusion recorded.
- [x] Activation evidence requirements defined: profile ID, rights, installed VoiceStudio capability, provider route, timestamp and rollback setting.
- [x] Measurement plan defined: time to first playable audio, cold/warm latency, interruption, pronunciation/profile consistency and worker-unavailable fallback.
- [ ] Owner supplies an authorised saved profile ID and confirms rights.
- [ ] Engineer verifies the installed VoiceStudio capability without copying voice data into Git.
- [ ] Engineer runs synthetic text-to-speech/transcription checks with no real conversation.
- [ ] Owner reviews the measurements and explicitly enables voice.

## Safe activation and rollback

Activation is a separate owner-approved change. It must write only local redacted configuration, verify the profile before playback, preserve text fallback, and record a bounded receipt. Rollback disables the voice route and leaves text chat/task state intact. No release or production change is authorised by this document.
