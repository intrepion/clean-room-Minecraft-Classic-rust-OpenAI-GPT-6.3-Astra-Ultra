import { ExternalE2EEKeyProvider, isE2EESupported, Room, RoomEvent, Track } from 'livekit-client';
import Worker from 'livekit-client/e2ee-worker?worker';
import type { Grant, Speaker, Link } from './voice';

// Loaded only after explicit opt-in. The key is independent of the server grant.
export async function connect(grant: Grant, key: string, signal: AbortSignal,
                              output: (id: string, speaker?: Speaker) => void,
                              speaking: (ids: string[]) => void, failed: () => void): Promise<Link> {
  if (!isE2EESupported()) throw new Error('Encryption unsupported');
  const worker = new Worker();
  const keyProvider = new ExternalE2EEKeyProvider();
  const room = new Room({encryption: {keyProvider, worker}});
  let mic: MediaStreamTrack | undefined;
  let audioContext: AudioContext | undefined;
  let outgoing: MediaStreamTrack | undefined;
  function stop() {
    mic?.stop();
    outgoing?.stop();
    if (audioContext) void audioContext.close();
    room.removeAllListeners();
    void room.disconnect().finally(() => worker.terminate());
  }
  signal.addEventListener('abort', stop, {once:true});
  room.on(RoomEvent.Disconnected, failed)
    .on(RoomEvent.Reconnecting, failed)
    .on(RoomEvent.EncryptionError, failed)
    .on(RoomEvent.ActiveSpeakersChanged, players => {
      speaking(players.filter(p => !p.isLocal).map(p => p.identity));
    })
    .on(RoomEvent.TrackSubscribed, (track, publication, peer) => {
      if (signal.aborted || track.kind !== Track.Kind.Audio || !publication.isEncrypted) return;
      const audio = track.attach();
      audio.muted = true;
      document.body.append(audio);
      output(peer.identity, {
        volume(value) { audio.muted = value === 0; audio.volume = value; },
        remove() { track.detach(audio); audio.remove(); },
      });
    })
    .on(RoomEvent.TrackUnsubscribed, (_, __, peer) => output(peer.identity));
  await keyProvider.setKey(key);
  signal.throwIfAborted();
  await room.setE2EEEnabled(true);
  signal.throwIfAborted();
  await room.connect(grant.url, grant.token);
  signal.throwIfAborted();
  await room.startAudio();
  if (!room.localParticipant.isE2EEEnabled) throw new Error('Encryption required');
  signal.throwIfAborted();
  const stream = await navigator.mediaDevices.getUserMedia({audio:true});
  mic = stream.getAudioTracks()[0];
  if (signal.aborted) { mic.stop(); signal.throwIfAborted(); }
  // Publishing can re-enable a disabled MediaStreamTrack. Keep the actual
  // microphone upstream of a closed gain node and never publish it directly.
  audioContext = new AudioContext();
  const gate = audioContext.createGain();
  gate.gain.value = 0;
  const destination = audioContext.createMediaStreamDestination();
  audioContext.createMediaStreamSource(stream).connect(gate).connect(destination);
  outgoing = destination.stream.getAudioTracks()[0];
  await audioContext.resume();
  signal.throwIfAborted();
  const publication = await room.localParticipant.publishTrack(outgoing, {source:Track.Source.Microphone});
  if (!publication.isEncrypted || signal.aborted) { mic.stop(); throw new Error('Voice stopped'); }
  mic.onended = failed;
  return {
    talk(held) {
      gate.gain.value = held && !signal.aborted && room.localParticipant.isE2EEEnabled ? 1 : 0;
    }, stop,
  };
}
