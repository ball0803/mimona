/**
 * The blend's sounds, each keyed by the phone it is sounding.
 *
 * WHY THE KEY IS THE PHONE AND NOT ITS PLACE IN THE MIX: the hand's place decides which phone is
 * under it and which one it is moving towards, and those two swap when the hand crosses a
 * boundary. Keyed by place, the swap tore down the sound that was already playing and started it
 * again — the grain restarted in the middle of the word, and a stop's release clicked a second
 * time on top of the first. Keyed by the phone, the sound that continues goes on sounding, and
 * only the sound the hand has left is faded out.
 */
import type { SustainedPhone } from "./contract.ts";

/** One of the sounds the blend mixes: a phone's steady sound, and the gain it plays at. */
export interface BlendSlot {
  phone: SustainedPhone;
  source: AudioBufferSourceNode;
  gain: GainNode;
}

/** The blend's sounds, and which phone each one is sounding. */
export class BlendSlots {
  private readonly byPhone = new Map<SustainedPhone, BlendSlot>();

  /**
   * The slot for a phone, made if it is not sounding yet.
   *
   * THE SAME PHONE GIVES THE SAME SLOT BACK: that is what makes the sound continue across a
   * boundary instead of restarting.
   */
  acquire(phone: SustainedPhone, make: () => BlendSlot): BlendSlot {
    const existing = this.byPhone.get(phone);
    if (existing) return existing;
    const slot = make();
    this.byPhone.set(phone, slot);
    return slot;
  }

  /**
   * The sounds the hand has left: faded out, so only what the hand wants is sounding.
   *
   * THE SLOT LEAVES THE MAP AT ONCE, WHILE ITS FADE IS STILL AUDIBLE: the map is what the hand
   * asks for sound by, so a sound the hand has left must not be handed back to it — or the hand
   * would find the same phone still in the map and hear it restart.
   */
  prune(wanted: Iterable<SustainedPhone>, fade: (slot: BlendSlot) => void): void {
    const keep = new Set(wanted);
    for (const [phone, slot] of this.byPhone) {
      if (keep.has(phone)) continue;
      this.byPhone.delete(phone);
      fade(slot);
    }
  }

  /** Every sound that is sounding now. */
  all(): BlendSlot[] {
    return [...this.byPhone.values()];
  }

  /** Forget every sound, for the sounds that are stopped outright rather than faded. */
  clear(): void {
    this.byPhone.clear();
  }

  /** How many sounds are sounding now. */
  get size(): number {
    return this.byPhone.size;
  }
}
