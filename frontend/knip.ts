import type { KnipConfig } from 'knip'
import { parse, type SFCScriptBlock, type SFCStyleBlock } from 'vue/compiler-sfc'

function getScriptBlockContent(block: SFCScriptBlock | null): string[] {
  if (!block) return []
  if (block.src) return [`import '${block.src}'`]
  return [block.content]
}

function getStyleBlockContent(block: SFCStyleBlock | null): string[] {
  if (!block) return []
  if (block.src) return [`@import '${block.src}';`]
  return [block.content]
}

function getStyleImports(content: string): string {
  return [...content.matchAll(/(?<=@)import[^;]+/g)].join('\n')
}

const config: KnipConfig = {
  // Test and config files execute directly, so they are roots too. Without
  // them knip treats the whole test tree (and config-only deps) as unreachable.
  entry: ['src/main.ts', 'tests/**/*.ts', 'src/**/*.test.ts', 'src/**/*.browser.test.ts'],
  // An export used only inside its own file is not dead code; it is
  // over-exported. Report those separately, not as unused.
  ignoreExportsUsedInFile: true,
  // Consumed by tooling rather than imported: spectral runs via `npm exec`
  // from the justfile, and path-browserify is a vite/vitest alias target.
  ignoreDependencies: ['@stoplight/spectral-cli', 'path-browserify'],
  compilers: {
    vue: (text, filename) => {
      const { descriptor } = parse(text, { filename, sourceMap: false })
      return [
        ...getScriptBlockContent(descriptor.script),
        ...getScriptBlockContent(descriptor.scriptSetup),
        ...descriptor.styles.flatMap(getStyleBlockContent).map(getStyleImports)
      ].join('\n')
    }
  }
}

export default config
