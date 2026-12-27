// Pure-Node PNG window-shot trimmer and continuous-corner alpha masker (zero dependencies).
//
// `kit-canvas snapshot` captures full app windows on an opaque `sunken` stage with 24pt padding
// around the window chrome (where the baked-in window shadow clips at the stage edge). This helper
// detects that exact padded frame, trims it to the window's inner rim, and applies a supersampled
// anti-aliased continuous-corner alpha mask matching `WindowFrame`'s `rounded-window` (18pt).
import { readFileSync, writeFileSync } from 'node:fs'
import { deflateSync, inflateSync } from 'node:zlib'

const PNG_SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])
const DEFAULT_PADDING_PT = 24
// Measured against Rune's `rounded-window corner-continuous` (18pt radius): a superellipse of
// half-extent 26pt (52px @2x) and exponent 3.3 matches the rendered inner rim to <0.35px.
const CORNER_EXTENT_PT = 26
const CORNER_EXPONENT = 3.3
const SUPERSAMPLE = 6

const CRC_TABLE = (() => {
  const table = new Uint32Array(256)
  for (let n = 0; n < 256; n++) {
    let c = n
    for (let k = 0; k < 8; k++) {
      c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1)
    }
    table[n] = c >>> 0
  }
  return table
})()

function crc32(buf) {
  let c = 0xffffffff
  for (let i = 0; i < buf.length; i++) {
    c = CRC_TABLE[(c ^ buf[i]) & 0xff] ^ (c >>> 8)
  }
  return (c ^ 0xffffffff) >>> 0
}

function makeChunk(type, data) {
  const typeBuf = Buffer.from(type, 'ascii')
  const lenBuf = Buffer.alloc(4)
  lenBuf.writeUInt32BE(data.length, 0)
  const crcBuf = Buffer.alloc(4)
  crcBuf.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])), 0)
  return Buffer.concat([lenBuf, typeBuf, data, crcBuf])
}

export function decodePng(filePath) {
  const buf = readFileSync(filePath)
  if (buf.length < 33 || !buf.subarray(0, 8).equals(PNG_SIGNATURE)) {
    throw new Error(`trim-window-shot: not a valid PNG: ${filePath}`)
  }
  let pos = 8
  let width = 0
  let height = 0
  let bitDepth = 0
  let colorType = 0
  const idatChunks = []

  while (pos + 12 <= buf.length) {
    const length = buf.readUInt32BE(pos)
    const type = buf.subarray(pos + 4, pos + 8).toString('ascii')
    const data = buf.subarray(pos + 8, pos + 8 + length)
    pos += 12 + length
    if (type === 'IHDR') {
      width = data.readUInt32BE(0)
      height = data.readUInt32BE(4)
      bitDepth = data[8]
      colorType = data[9]
    } else if (type === 'IDAT') {
      idatChunks.push(data)
    } else if (type === 'IEND') {
      break
    }
  }

  if (bitDepth !== 8 || (colorType !== 2 && colorType !== 6)) {
    throw new Error(`trim-window-shot: unsupported PNG format (depth=${bitDepth}, colorType=${colorType})`)
  }

  const bpp = colorType === 6 ? 4 : 3
  const stride = width * bpp
  const inflated = inflateSync(Buffer.concat(idatChunks))
  const pixels = new Uint8Array(height * stride)

  for (let y = 0; y < height; y++) {
    const rowStart = y * (stride + 1)
    const filter = inflated[rowStart]
    const outStart = y * stride
    for (let i = 0; i < stride; i++) {
      const raw = inflated[rowStart + 1 + i]
      const a = i >= bpp ? pixels[outStart + i - bpp] : 0
      const b = y > 0 ? pixels[outStart - stride + i] : 0
      const c = (y > 0 && i >= bpp) ? pixels[outStart - stride + i - bpp] : 0
      let value = raw
      if (filter === 1) {
        value = (raw + a) & 0xff
      } else if (filter === 2) {
        value = (raw + b) & 0xff
      } else if (filter === 3) {
        value = (raw + ((a + b) >> 1)) & 0xff
      } else if (filter === 4) {
        const p = a + b - c
        const pa = Math.abs(p - a)
        const pb = Math.abs(p - b)
        const pc = Math.abs(p - c)
        const pr = (pa <= pb && pa <= pc) ? a : (pb <= pc ? b : c)
        value = (raw + pr) & 0xff
      }
      pixels[outStart + i] = value
    }
  }

  // Normalize to RGBA.
  if (bpp === 4) {
    return { width, height, rgba: pixels }
  }
  const rgba = new Uint8Array(width * height * 4)
  for (let i = 0, j = 0; i < pixels.length; i += 3, j += 4) {
    rgba[j] = pixels[i]
    rgba[j + 1] = pixels[i + 1]
    rgba[j + 2] = pixels[i + 2]
    rgba[j + 3] = 255
  }
  return { width, height, rgba }
}

export function encodePngRgba(filePath, width, height, rgba) {
  const ihdr = Buffer.alloc(13)
  ihdr.writeUInt32BE(width, 0)
  ihdr.writeUInt32BE(height, 4)
  ihdr[8] = 8 // 8-bit depth
  ihdr[9] = 6 // RGBA
  ihdr[10] = 0
  ihdr[11] = 0
  ihdr[12] = 0

  const stride = width * 4
  const raw = Buffer.alloc(height * (stride + 1))
  for (let y = 0; y < height; y++) {
    const out = y * (stride + 1)
    const src = y * stride
    raw[out] = 1 // Sub filter: fast and compresses UI chrome cleanly
    for (let i = 0; i < stride; i++) {
      const left = i >= 4 ? rgba[src + i - 4] : 0
      raw[out + 1 + i] = (rgba[src + i] - left) & 0xff
    }
  }

  const compressed = deflateSync(raw, { level: 6 })
  const outBuf = Buffer.concat([
    PNG_SIGNATURE,
    makeChunk('IHDR', ihdr),
    makeChunk('IDAT', compressed),
    makeChunk('IEND', Buffer.alloc(0)),
  ])
  writeFileSync(filePath, outBuf)
}

function hasPaddedWindowFrame(width, height, rgba, pad) {
  if (width <= pad * 2 + 64 || height <= pad * 2 + 64) {
    return false
  }
  const luma = (x, y) => {
    const off = (y * width + x) * 4
    return (rgba[off] + rgba[off + 1] + rgba[off + 2]) / 3
  }
  // Confirm uniform opaque outer corners (the sunken canvas background).
  const corner = luma(2, 2)
  const corners = [
    luma(width - 3, 2),
    luma(2, height - 3),
    luma(width - 3, height - 3),
  ]
  if (corners.some(v => Math.abs(v - corner) > 6)) {
    return false
  }
  // Confirm the bright 0.5pt inner window rim sits right at `pad` on all four sides,
  // directly adjacent to the darker 1pt outer window outline at `pad - 1`.
  const mx = width >> 1
  const my = height >> 1
  const topJump = luma(mx, pad) - luma(mx, pad - 1)
  const bottomJump = luma(mx, height - 1 - pad) - luma(mx, height - pad)
  const leftJump = luma(pad, my) - luma(pad - 1, my)
  const rightJump = luma(width - 1 - pad, my) - luma(width - pad, my)
  return topJump > 30 && bottomJump > 30 && leftJump > 30 && rightJump > 30
}

function cornerCoverage(dx, dy, extent, exponent) {
  if (dx >= extent || dy >= extent) {
    return 1
  }
  let inside = 0
  const inv = 1 / SUPERSAMPLE
  for (let sy = 0; sy < SUPERSAMPLE; sy++) {
    const py = dy + (sy + 0.5) * inv
    const uy = Math.max(0, (extent - py) / extent)
    const uyPow = uy ** exponent
    for (let sx = 0; sx < SUPERSAMPLE; sx++) {
      const px = dx + (sx + 0.5) * inv
      const ux = Math.max(0, (extent - px) / extent)
      if (ux ** exponent + uyPow <= 1) {
        inside++
      }
    }
  }
  return inside / (SUPERSAMPLE * SUPERSAMPLE)
}

/**
 * Trims a padded `kit-canvas` window screenshot PNG to its exact window chrome bounds and writes
 * a crisp anti-aliased continuous-corner RGBA PNG to `destPng`.
 */
export function trimWindowShotPng(srcPng, destPng, scale = 2) {
  const { width, height, rgba } = decodePng(srcPng)
  const pad = Math.round(DEFAULT_PADDING_PT * scale)

  if (!hasPaddedWindowFrame(width, height, rgba, pad)) {
    encodePngRgba(destPng, width, height, rgba)
    return { trimmed: false, width, height }
  }

  const outWidth = width - pad * 2
  const outHeight = height - pad * 2
  const out = new Uint8Array(outWidth * outHeight * 4)
  const extent = CORNER_EXTENT_PT * scale

  // Precompute the top-left corner alpha tile once and mirror it across all four corners.
  const tileSize = Math.ceil(extent)
  const cornerAlpha = new Uint8Array(tileSize * tileSize)
  for (let y = 0; y < tileSize; y++) {
    for (let x = 0; x < tileSize; x++) {
      cornerAlpha[y * tileSize + x] = Math.round(cornerCoverage(x, y, extent, CORNER_EXPONENT) * 255)
    }
  }

  for (let y = 0; y < outHeight; y++) {
    const srcRow = (y + pad) * width * 4
    const dstRow = y * outWidth * 4
    const dy = Math.min(y, outHeight - 1 - y)
    for (let x = 0; x < outWidth; x++) {
      const srcOff = srcRow + (x + pad) * 4
      const dstOff = dstRow + x * 4
      const dx = Math.min(x, outWidth - 1 - x)
      let alpha = rgba[srcOff + 3]
      if (dx < tileSize && dy < tileSize) {
        const mask = cornerAlpha[dy * tileSize + dx]
        alpha = Math.round((alpha * mask) / 255)
      }
      if (alpha === 0) {
        out[dstOff] = 0
        out[dstOff + 1] = 0
        out[dstOff + 2] = 0
        out[dstOff + 3] = 0
      } else {
        out[dstOff] = rgba[srcOff]
        out[dstOff + 1] = rgba[srcOff + 1]
        out[dstOff + 2] = rgba[srcOff + 2]
        out[dstOff + 3] = alpha
      }
    }
  }

  encodePngRgba(destPng, outWidth, outHeight, out)
  return { trimmed: true, width: outWidth, height: outHeight }
}
