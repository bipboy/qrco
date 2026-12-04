import { BstButton, BstIconWand } from '@bipboys/basestrom';
import { on } from '@ember/modifier';
import type Owner from '@ember/owner';
import didInsert from '@ember/render-modifiers/modifiers/did-insert';
import Component from '@glimmer/component';
import { t } from 'ember-intl';
import './random-button.css';

export interface RandomButtonSignature {
  Args: {
    onClick: () => void;
  };
  Element: HTMLDivElement;
}

// ── Particle ─────────────────────────────────────────────────────────

interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  size: number;
  color: string;
  age: number;
  lifetime: number;
  rotation: number;
  rotSpeed: number;
}

const SPARKLE_COLORS = [
  'hsl(280, 90%, 65%)',
  'hsl(200, 95%, 60%)',
  'hsl(340, 90%, 65%)',
  'hsl(50, 95%, 60%)',
  'hsl(160, 85%, 55%)',
  'hsl(30, 95%, 60%)',
];

const RADIUS = 20;

function spawnParticle(btnW: number, btnH: number): Particle {
  const perimeter = 2 * (btnW + btnH);
  let d = Math.random() * perimeter;
  const bL = RADIUS;
  const bT = RADIUS;

  let x: number;
  let y: number;
  let nx: number;
  let ny: number;

  if (d < btnW) {
    x = bL + d;
    y = bT;
    nx = 0;
    ny = -1;
  } else if (d < btnW + btnH) {
    d -= btnW;
    x = bL + btnW;
    y = bT + d;
    nx = 1;
    ny = 0;
  } else if (d < 2 * btnW + btnH) {
    d -= btnW + btnH;
    x = bL + btnW - d;
    y = bT + btnH;
    nx = 0;
    ny = 1;
  } else {
    d -= 2 * btnW + btnH;
    x = bL;
    y = bT + btnH - d;
    nx = -1;
    ny = 0;
  }

  const spread = (Math.random() - 0.5) * (Math.PI / 3);
  const c = Math.cos(spread);
  const s = Math.sin(spread);
  const speed = 7.5 + Math.random() * 12;

  return {
    x,
    y,
    vx: (nx * c - ny * s) * speed,
    vy: (nx * s + ny * c) * speed,
    size: 2.5 + Math.random() * 3.5,
    color: SPARKLE_COLORS[Math.floor(Math.random() * SPARKLE_COLORS.length)]!,
    age: 0,
    lifetime: 0.5 + Math.random() * 0.7,
    rotation: Math.random() * Math.PI * 2,
    rotSpeed: (Math.random() > 0.5 ? 1 : -1) * (2.75 + Math.random() * 3.25),
  };
}

// ── Component ────────────────────────────────────────────────────────

/**
 * Wraps the standard BstButton "Random" with a canvas sparkle effect
 * radiating from the button edges.
 */
export default class RandomButton extends Component<RandomButtonSignature> {
  private canvasEl: HTMLCanvasElement | null = null;
  private btnEl: HTMLElement | null = null;
  private animId: number | null = null;
  private particles: Particle[] = [];
  private lastTime = 0;
  private spawnAcc = 0;

  private btnW = 0;
  private btnH = 0;
  private cW = 0;
  private cH = 0;

  constructor(owner: Owner, args: RandomButtonSignature['Args']) {
    super(owner, args);
  }

  private handleInsert = (wrapEl: HTMLElement): void => {
    const canvas = wrapEl.querySelector(
      '.random-btn-sparkle-canvas'
    ) as HTMLCanvasElement | null;
    // The BstButton renders a <button> element inside the wrapper
    const btn = wrapEl.querySelector('button') as HTMLElement | null;
    if (!canvas || !btn) return;

    this.canvasEl = canvas;
    this.btnEl = btn;

    requestAnimationFrame(() => {
      this.measure();
      this.lastTime = performance.now();
      this.startLoop();
    });
  };

  willDestroy(): void {
    super.willDestroy();
    if (this.animId !== null) {
      cancelAnimationFrame(this.animId);
      this.animId = null;
    }
  }

  private measure(): void {
    const btn = this.btnEl!;
    const canvas = this.canvasEl!;
    const dpr = window.devicePixelRatio || 1;

    const btnRect = btn.getBoundingClientRect();
    this.btnW = btnRect.width;
    this.btnH = btnRect.height;

    this.cW = this.btnW + RADIUS * 2;
    this.cH = this.btnH + RADIUS * 2;

    canvas.style.width = `${this.cW}px`;
    canvas.style.height = `${this.cH}px`;
    canvas.style.left = `${btnRect.left - RADIUS}px`;
    canvas.style.top = `${btnRect.top - RADIUS}px`;
    canvas.width = this.cW * dpr;
    canvas.height = this.cH * dpr;

    const ctx = canvas.getContext('2d');
    if (ctx) ctx.scale(dpr, dpr);
  }

  private startLoop(): void {
    const loop = (now: number): void => {
      const dt = Math.min((now - this.lastTime) / 1000, 0.1);
      this.lastTime = now;
      this.reposition();
      this.tick(dt);
      this.animId = requestAnimationFrame(loop);
    };
    this.animId = requestAnimationFrame(loop);
  }

  private reposition(): void {
    const canvas = this.canvasEl;
    const btn = this.btnEl;
    if (!canvas || !btn) return;
    const r = btn.getBoundingClientRect();
    canvas.style.left = `${r.left - RADIUS}px`;
    canvas.style.top = `${r.top - RADIUS}px`;
  }

  private tick(dt: number): void {
    this.spawnAcc += dt * 12;
    while (this.spawnAcc >= 1) {
      this.spawnAcc -= 1;
      this.particles.push(spawnParticle(this.btnW, this.btnH));
    }

    const ctx = this.canvasEl?.getContext('2d');
    if (!ctx) return;

    ctx.clearRect(0, 0, this.cW, this.cH);

    const bL = RADIUS;
    const bT = RADIUS;
    const bR = RADIUS + this.btnW;
    const bB = RADIUS + this.btnH;

    const alive: Particle[] = [];
    for (const p of this.particles) {
      p.age += dt;
      if (p.age > p.lifetime) continue;

      p.x += p.vx * dt;
      p.y += p.vy * dt;

      const dx = Math.max(bL - p.x, 0, p.x - bR);
      const dy = Math.max(bT - p.y, 0, p.y - bB);
      const dist = Math.sqrt(dx * dx + dy * dy);

      const distFade = 1 - dist / RADIUS;
      if (distFade <= 0) continue;

      const ageFade = 1 - p.age / p.lifetime;
      const alpha = distFade * ageFade;
      if (alpha <= 0.01) continue;

      alive.push(p);

      ctx.save();
      ctx.globalAlpha = alpha;
      ctx.translate(p.x, p.y);
      ctx.rotate(p.rotation + p.age * p.rotSpeed);

      const size = p.size * (0.7 + 0.3 * Math.sin(p.age * 10));

      ctx.beginPath();
      for (let i = 0; i < 4; i++) {
        const a = (i * Math.PI) / 2;
        const ox = Math.cos(a) * size;
        const oy = Math.sin(a) * size;
        const ia = a + Math.PI / 4;
        const ix = Math.cos(ia) * size * 0.25;
        const iy = Math.sin(ia) * size * 0.25;
        if (i === 0) ctx.moveTo(ox, oy);
        else ctx.lineTo(ox, oy);
        ctx.lineTo(ix, iy);
      }
      ctx.closePath();
      ctx.fillStyle = p.color;
      ctx.shadowColor = p.color;
      ctx.shadowBlur = 3;
      ctx.fill();
      ctx.restore();
    }
    this.particles = alive;
  }

  <template>
    <div class="random-btn-wrap" {{didInsert this.handleInsert}} ...attributes>
      <canvas class="random-btn-sparkle-canvas"></canvas>
      <BstButton
        @kind="secondary"
        @size="xSmall"
        aria-label={{t "design.random.aria"}}
        {{on "click" @onClick}}
      >
        <:startEnhancer>
          <BstIconWand @size="16px" />
        </:startEnhancer>
        <:default>
          {{t "design.random"}}
        </:default>
      </BstButton>
    </div>
  </template>
}
