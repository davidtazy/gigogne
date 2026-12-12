// @vitest-environment node
import { execFileSync } from 'node:child_process'
import { mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect, test } from 'vitest'

test('la page intégrée à Gigogne est à jour (sinon : npm run build)', () => {
  const folder = mkdtempSync(join(tmpdir(), 'gigogne-'))
  try {
    execFileSync('npx', ['vite', 'build', '--outDir', folder, '--emptyOutDir'], {
      env: { ...process.env, NODE_ENV: 'production' },
      stdio: 'pipe',
    })
    expect(readdirSync(folder)).toEqual(['index.html'])
    const fresh = readFileSync(join(folder, 'index.html'), 'utf8')
    const embedded = readFileSync('../src/rendering/page.html', 'utf8')
    expect(embedded === fresh).toBe(true)
  } finally {
    rmSync(folder, { recursive: true })
  }
}, 30_000)
