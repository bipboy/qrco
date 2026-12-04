import Component from '@glimmer/component';
import { tracked } from '@glimmer/tracking';
import { modifier } from 'ember-modifier';
import './placeholder.css';

interface CanvasPlaceholderArgs {
  showRed?: boolean;
}

const GRID_SIZE = 20;
const CENTER = GRID_SIZE / 2;
const WAVE_SPEED = 0.05;
const MAX_RADIUS = Math.sqrt(2) * CENTER;

// Palettes from dark to light (0 is transparent)
const GRAY_PALETTE = [
  'rgba(0, 0, 0, 0)', // 0
  'rgba(200, 200, 200, 0.3)', // 1 (darkest)
  'rgba(210, 210, 210, 0.5)', // 2
  'rgba(220, 220, 220, 0.7)', // 3
  'rgba(230, 230, 230, 0.85)', // 4
  'rgba(240, 240, 240, 0.95)', // 5
  'rgba(245, 245, 245, 1)', // 6
  'rgba(250, 250, 250, 1)', // 7
  'rgba(255, 255, 255, 1)', // 8 (lightest)
];

const GRAY_PEAKS_PALETTE = [
  'rgba(0, 0, 0, 1)', // 0
  'rgba(0, 0, 0, 1)', // 1 (pure black)
  'rgba(80, 80, 80, 1)', // 2 (dark gray)
  'rgba(130, 130, 130, 1)', // 3 (medium gray)
  'rgba(170, 170, 170, 1)', // 4 (light gray)
  'rgba(200, 200, 200, 1)', // 5 (very light gray)
  'rgba(220, 220, 220, 1)', // 6 (lighter gray)
  'rgba(240, 240, 240, 1)', // 7 (almost white)
  'rgba(255, 255, 255, 1)', // 8 (pure white)
];

interface CellState {
  row: number;
  col: number;
  colorIndex: number;
  nextColorIndex: number;
  animationProgress: number;
  lastUpdateTime: number;
  updateInterval: number;
  useRedPalette: boolean;
  lastPaletteChangeTime: number;
  targetUseRedPalette: boolean;
  distanceFromCenter: number;
}

export default class CanvasPlaceholder extends Component<CanvasPlaceholderArgs> {
  @tracked canvasWidth = 0;
  @tracked canvasHeight = 0;
  cellStates: Map<string, CellState> = new Map();
  animationFrameId: number | null = null;
  impulseRadius = 0;
  impulseVelocity = 0;

  getRandomInterval(): number {
    return 400 + Math.random() * 800;
  }

  getRandomColorIndex(cell: CellState): number {
    const paletteLength = GRAY_PALETTE.length;
    const minVisibleIndex = 1;
    const maxVisibleIndex = paletteLength - 1;

    return (
      minVisibleIndex +
      Math.floor(Math.random() * (maxVisibleIndex - minVisibleIndex + 1))
    );
  }

  setupCanvas = modifier((element: HTMLCanvasElement) => {
    if (this.animationFrameId !== null) {
      cancelAnimationFrame(this.animationFrameId);
      this.animationFrameId = null;
    }

    if (!element.parentElement) return;

    const parent = element.parentElement;

    // Find the hidden image in the card container (parent).
    const card = parent.closest('.card');
    const placeholderImg = card?.querySelector(
      'img[alt="placeholder"]'
    ) as HTMLImageElement | null;

    // Wait if the image has not loaded yet.
    const setupCanvasWithImage = () => {
      if (placeholderImg && placeholderImg.naturalWidth > 0) {
        this.canvasWidth = placeholderImg.naturalWidth;
        this.canvasHeight = placeholderImg.naturalHeight;
      } else {
        const rect = parent.getBoundingClientRect();
        this.canvasWidth = rect.width;
        this.canvasHeight = rect.height;
      }

      element.width = this.canvasWidth;
      element.height = this.canvasHeight;

      this.initializeCells();
      this.startAnimation(element);
    };

    // If the image has already loaded.
    if (
      placeholderImg &&
      placeholderImg.complete &&
      placeholderImg.naturalWidth > 0
    ) {
      setupCanvasWithImage();
    } else if (placeholderImg) {
      // Wait for the image to load.
      placeholderImg.addEventListener('load', setupCanvasWithImage, {
        once: true,
      });
      // Otherwise, use the container size if the image does not load.
      setTimeout(setupCanvasWithImage, 100);
    } else {
      setupCanvasWithImage();
    }

    // Cleanup function (called when the component is removed).
    return () => {
      if (this.animationFrameId !== null) {
        cancelAnimationFrame(this.animationFrameId);
      }
      this.cellStates.clear();
    };
  });

  initializeCells() {
    this.cellStates.clear();
    for (let row = 0; row < GRID_SIZE; row++) {
      for (let col = 0; col < GRID_SIZE; col++) {
        const key = `${row},${col}`;
        const distanceFromCenter = Math.sqrt(
          Math.pow(row - CENTER, 2) + Math.pow(col - CENTER, 2)
        );
        const cell: CellState = {
          row,
          col,
          colorIndex: 0,
          nextColorIndex: 0,
          animationProgress: 0,
          lastUpdateTime: Math.random() * 1000,
          updateInterval: this.getRandomInterval(),
          useRedPalette: false,
          lastPaletteChangeTime: 0,
          targetUseRedPalette: false,
          distanceFromCenter,
        };
        cell.colorIndex = this.getRandomColorIndex(cell);
        cell.nextColorIndex = this.getRandomColorIndex(cell);
        this.cellStates.set(key, cell);
      }
    }
  }

  startAnimation(canvas: HTMLCanvasElement) {
    const animate = (currentTime: number) => {
      this.updateCellAnimations(currentTime);
      this.drawCanvas(canvas);
      this.animationFrameId = requestAnimationFrame(animate);
    };

    this.animationFrameId = requestAnimationFrame(animate);
  }

  updateCellAnimations(currentTime: number) {
    if (this.args.showRed) {
      this.impulseVelocity += WAVE_SPEED;
      this.impulseRadius += this.impulseVelocity;

      if (this.impulseRadius > MAX_RADIUS) {
        this.impulseRadius = MAX_RADIUS;
      }

      for (const [key, cell] of this.cellStates.entries()) {
        const distance = cell.distanceFromCenter;
        cell.useRedPalette = distance <= this.impulseRadius;

        const elapsed = currentTime - cell.lastUpdateTime;
        if (elapsed >= cell.updateInterval) {
          cell.colorIndex = cell.nextColorIndex;
          cell.nextColorIndex = this.getRandomColorIndex(cell);
          cell.animationProgress = 0;
          cell.lastUpdateTime = currentTime;
          cell.updateInterval = this.getRandomInterval();
        }
      }
    } else {
      this.impulseRadius = 0;
      this.impulseVelocity = 0;
      for (const [key, cell] of this.cellStates.entries()) {
        cell.useRedPalette = false;
        const elapsed = currentTime - cell.lastUpdateTime;
        if (elapsed >= cell.updateInterval) {
          cell.colorIndex = cell.nextColorIndex;
          cell.nextColorIndex = this.getRandomColorIndex(cell);
          cell.lastUpdateTime = currentTime;
          cell.updateInterval = this.getRandomInterval();
        }
      }
    }
  }

  drawCanvas(canvas: HTMLCanvasElement) {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const width = canvas.width;
    const height = canvas.height;

    ctx.clearRect(0, 0, width, height);

    const cellSize = Math.max(width, height) / GRID_SIZE;

    for (let row = 0; row < GRID_SIZE; row++) {
      for (let col = 0; col < GRID_SIZE; col++) {
        const key = `${row},${col}`;
        const cell = this.cellStates.get(key);
        if (cell) {
          const palette = cell.useRedPalette
            ? GRAY_PEAKS_PALETTE
            : GRAY_PALETTE;

          const colorIndex = Math.max(
            0,
            Math.min(cell.colorIndex, palette.length - 1)
          );
          const currentColor = palette[colorIndex] as string;

          ctx.fillStyle = currentColor;
          ctx.fillRect(col * cellSize, row * cellSize, cellSize, cellSize);
        }
      }
    }
  }

  <template>
    <canvas {{this.setupCanvas}} class="placeholder__canvas">
    </canvas>
  </template>
}
