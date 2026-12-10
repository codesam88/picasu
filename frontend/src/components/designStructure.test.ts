import { describe, expect, test } from 'vitest'
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join, relative } from 'node:path'
import { fileURLToPath } from 'node:url'
import {
  findHardcodedColors,
  unresolvedComponents,
  usesBaseModal,
  usesRawDialog
} from './designStructure'
import allowlist from './designStructure.allowlist.json'

const here = fileURLToPath(new URL('.', import.meta.url))
const pageDir = join(here, 'Page')
const modalDir = join(here, 'Modal')

function templateOf(file: string): string {
  const src = readFileSync(file, 'utf8')
  const m = /<template>([\s\S]*)<\/template>/.exec(src)
  return m?.[1] ?? ''
}

function scriptOf(file: string): string {
  const src = readFileSync(file, 'utf8')
  const m = /<script\b[^>]*>([\s\S]*)<\/script\b[^>]*>/gi.exec(src)
  return m?.[1] ?? ''
}

function topLevelPages(): string[] {
  return readdirSync(pageDir)
    .filter((f) => f.endsWith('.vue'))
    .map((f) => join(pageDir, f))
}

function modalCandidates(): string[] {
  return readdirSync(modalDir)
    .filter((f) => f.endsWith('.vue') && f !== 'BaseModal.vue' && f !== 'ShareModalBase.vue')
    .map((f) => join(modalDir, f))
    .filter((f) => usesRawDialog(templateOf(f)))
}

describe('designStructure helpers', () => {
  test('detects BaseModal usage', () => {
    expect(usesBaseModal('<BaseModal title="x"><p>hi</p></BaseModal>')).toBe(true)
    expect(usesBaseModal('<ShareModalBase><p>hi</p></ShareModalBase>')).toBe(true)
    expect(usesBaseModal('<v-dialog><p>hi</p></v-dialog>')).toBe(false)
  })

  test('detects raw v-dialog bypass', () => {
    expect(usesRawDialog('<v-dialog max-width="400"><p>hi</p></v-dialog>')).toBe(true)
    expect(usesRawDialog('<BaseModal title="x"><p>hi</p></BaseModal>')).toBe(false)
  })

  test('unresolvedComponents flags missing imports', () => {
    expect(unresolvedComponents('<BaseModal/>', `import BaseModal from './BaseModal.vue'`)).toEqual(
      []
    )
    expect(unresolvedComponents('<BaseModal/>', '')).toEqual(['BaseModal'])
    expect(unresolvedComponents('<v-dialog/><VDialog/><Transition/>', '')).toEqual([])
  })
})

describe('design structure', () => {
  test('top-level pages render through PageTemplate', () => {
    const offenders = topLevelPages().filter((f) => !templateOf(f).includes('PageTemplate'))
    expect(offenders, `pages bypassing PageTemplate: ${offenders.join(', ')}`).toEqual([])
  })

  test('no modals bypass BaseModal', () => {
    const offenders = modalCandidates().filter((f) => {
      const t = templateOf(f)
      return !usesBaseModal(t)
    })
    expect(offenders, `modals bypassing BaseModal: ${offenders.join(', ')}`).toEqual([])
  })
})

function allComponentFiles(): string[] {
  const out: string[] = []
  const walk = (dir: string): void => {
    for (const f of readdirSync(dir)) {
      const p = join(dir, f)
      if (statSync(p).isDirectory()) walk(p)
      else if (f.endsWith('.vue')) out.push(p)
    }
  }
  walk(here)
  return out
}

describe('component resolution', () => {
  test('all component tags resolve to imports', () => {
    const offenders: string[] = []
    for (const f of allComponentFiles()) {
      const bad = unresolvedComponents(templateOf(f), scriptOf(f))
      if (bad.length > 0) offenders.push(`${f}: ${bad.join(', ')}`)
    }
    expect(offenders, `unresolved component tags: ${offenders.join('; ')}`).toEqual([])
  })
})

describe('findHardcodedColors', () => {
  test('flags hex and rgb() literals in style blocks, not tokens', () => {
    const src = [
      '<template><div class="a"/></template>',
      '<style scoped>',
      '.a { color: #fff; }',
      '.b { border-color: rgb(var(--v-theme-primary)); }',
      '.c { background: rgba(var(--v-theme-on-surface), 0.12); }',
      '.d { background: rgba(0, 0, 0, 0.4); }',
      '</style>'
    ].join('\n')
    const hits = findHardcodedColors(src)
    expect(hits.map((h) => h.line)).toEqual([3, 6])
  })

  test('flags literals in style and color attributes, ignores tokens', () => {
    const src = '<v-text-field bg-color="#2a2a2a" color="primary" :style="x" />'
    const hits = findHardcodedColors(src)
    expect(hits).toHaveLength(1)
    expect(hits[0]?.text).toContain('#2a2a2a')
  })

  test('ignores scripts, comments, and copy', () => {
    const src = [
      '<template><div title="use #fff sparingly"/></template>',
      '<script setup lang="ts">',
      "const paint = '#ff0000'",
      "const css = 'color: rgb(1, 2, 3)'",
      '</script>'
    ].join('\n')
    expect(findHardcodedColors(src)).toEqual([])
  })

  test('whole-file mode scans stylesheets and inline style objects', () => {
    const src = [
      '// docs mention #fff, but this is a comment',
      ".chip { color: 'black'; }",
      "background: 'linear-gradient(#000, transparent)'"
    ].join('\n')
    expect(findHardcodedColors(src)).toEqual([])
    const hits = findHardcodedColors(src, { wholeFile: true })
    expect(hits.map((h) => h.line)).toEqual([2, 3])
  })
})

describe('theme hygiene', () => {
  const frontendRoot = join(here, '..', '..')
  const scopeDirs = [join(here), join(frontendRoot, 'src', 'style')]
  const scopeExts = new Set(['.vue', '.ts', '.scss'])
  // The scanner source itself embeds color literals in its patterns and docs;
  // it is tooling, not a styled surface.
  const skipFiles = new Set(['src/components/designStructure.ts'])

  function hygieneFiles(): string[] {
    const out: string[] = []
    const walk = (dir: string): void => {
      for (const f of readdirSync(dir)) {
        const p = join(dir, f)
        if (statSync(p).isDirectory()) {
          if (f === 'node_modules' || f === 'dist') continue
          walk(p)
        } else if ([...scopeExts].some((e) => f.endsWith(e)) && !f.endsWith('.test.ts')) {
          out.push(p)
        }
      }
    }
    for (const dir of scopeDirs) walk(dir)
    return out.sort()
  }

  test('no hardcoded colors outside the allowlist, no stale allowlist entries', () => {
    const entries = (allowlist as { entries: { file: string; match: string; reason: string }[] })
      .entries
    for (const e of entries) {
      expect(
        e.reason.trim().length,
        `allowlist entry without reason: ${e.file} :: ${e.match}`
      ).toBeGreaterThan(0)
    }
    const used = new Set<number>()
    const offenders: string[] = []
    for (const file of hygieneFiles()) {
      const rel = relative(join(frontendRoot), file).replace(/\\/g, '/')
      if (skipFiles.has(rel)) continue
      const src = readFileSync(file, 'utf8')
      // .vue files carry styles in <style> blocks and template attributes;
      // .ts/.scss files are style sources throughout.
      const hits = findHardcodedColors(src, { wholeFile: !file.endsWith('.vue') })
      for (const hit of hits) {
        const idx = entries.findIndex((e) => e.file === rel && hit.text.includes(e.match))
        if (idx === -1) offenders.push(`${rel}:${hit.line}: ${hit.text}`)
        else used.add(idx)
      }
    }
    expect(offenders, `hardcoded colors:\n${offenders.join('\n')}`).toEqual([])
    const stale = entries.filter((_, i) => !used.has(i))
    expect(
      stale,
      `stale allowlist entries:\n${stale.map((e) => `${e.file} :: ${e.match}`).join('\n')}`
    ).toEqual([])
  })
})
