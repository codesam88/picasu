import { logout as logoutApi } from '@/api/users'
import { useAlbumStore } from '@/store/albumStore'
import { useConstStore } from '@/store/constStore'
import { useRedirectionStore } from '@/store/redirectionStore'
import { useSessionStore } from '@/store/sessionStore'
import { useTokenStore } from '@/store/tokenStore'
import { applyVuetifyTheme } from '@/script/utils/vuetifyTheme'

export const performLogout = async (
  push: (location: { name: string }) => Promise<unknown>
): Promise<void> => {
  // The session cookie is HttpOnly, so only the server can clear it. Local
  // state is cleared unconditionally first, so logout sticks even when the
  // round trip fails (offline backend, dropped connection).
  useSessionStore('mainId').clearProfile()

  // Identity is gone: reload the logged-out (global) theme.
  const constStore = useConstStore('mainId')
  await constStore.loadThemeFor(null)
  applyVuetifyTheme(constStore.theme)

  // The album tree is per-viewer (own + granted rows): drop it so the next
  // session cannot see the previous user's albums before its own fetch.
  useAlbumStore('mainId').clearAll()

  const tokenStore = useTokenStore('mainId')
  tokenStore.timestampToken = null
  tokenStore.assetTokenMap.clear()

  const redirectionStore = useRedirectionStore('mainId')
  redirectionStore.redirection = null

  try {
    await logoutApi()
  } catch {
    // Local state above is already cleared; a failed round trip only means
    // the server-side cookie outlives us until expiry.
  }

  await push({ name: 'login' })
}
