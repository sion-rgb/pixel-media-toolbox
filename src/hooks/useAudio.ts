import { useCallback, useEffect, useRef } from "react";
import type { AppSettings } from "../types";

const sfxFiles: Record<string, string> = { click: "/audio/click.wav", success: "/audio/success.wav", error: "/audio/error.wav", drop: "/audio/drop.wav", start: "/audio/job-start.wav" };

export function useAudio(settings: AppSettings) {
  const bgm = useRef<HTMLAudioElement | null>(null);
  useEffect(() => {
    bgm.current?.pause(); bgm.current = null;
    if (!settings.bgm) return;
    const audio = new Audio(`/audio/${settings.bgmTrack}.wav`); audio.loop = true; audio.volume = Math.min(0.35, settings.volume * 0.4); bgm.current = audio;
    void audio.play().catch(() => undefined);
    return () => audio.pause();
  }, [settings.bgm, settings.bgmTrack, settings.volume]);
  return useCallback((name: keyof typeof sfxFiles) => {
    if (!settings.uiSounds) return; const audio = new Audio(sfxFiles[name]); audio.volume = Math.min(0.4, settings.volume); void audio.play().catch(() => undefined);
  }, [settings.uiSounds, settings.volume]);
}
