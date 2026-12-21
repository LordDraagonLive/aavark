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
- [x] Added a read-only local installation/loopback health probe at `desktop/voice_probe.py`.
- [x] Added opt-in startup integration (`AARVAK_AUTOSTART_VOICESTUDIO=1`) that launches only the installed loopback VoiceStudio executable and waits for port 3900.
- [ ] Owner supplies an authorised saved profile ID and confirms rights.
- [ ] Engineer verifies the installed VoiceStudio capability without copying voice data into Git.
- [ ] Engineer runs synthetic text-to-speech/transcription checks with no real conversation.
- [ ] Owner reviews the measurements and explicitly enables voice.

## Safe activation and rollback

Activation is a separate owner-approved change. It must write only local redacted configuration, verify the profile before playback, preserve text fallback, and record a bounded receipt. Rollback disables the voice route and leaves text chat/task state intact. No release or production change is authorised by this document.

Run `python -B desktop/voice_probe.py` for installation metadata, or add `--health` after VoiceStudio is already running. A health result does not prove profile rights, synthesis quality or production readiness.

The startup hook is deliberately opt-in for this PR. Set `AARVAK_AUTOSTART_VOICESTUDIO=1` in the local launch environment after owner review; unset it to keep VoiceStudio closed. It does not read or select a profile and does not open a microphone.
