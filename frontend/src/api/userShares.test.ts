import { describe, expect, test, vi, beforeEach } from 'vitest'
import axios from 'axios'

vi.mock('axios')

const mockedAxios = axios as unknown as {
  get: ReturnType<typeof vi.fn>
  post: ReturnType<typeof vi.fn>
  delete: ReturnType<typeof vi.fn>
}

beforeEach(() => {
  vi.resetAllMocks()
})

const share = {
  sharer: 'alice',
  recipient: 'bob',
  subject: { type: 'root' as const },
  permission: 'read' as const
}

describe('user shares api', () => {
  test('createUserShare posts recipient + root subject to /post/user-shares', async () => {
    const { createUserShare } = await import('./userShares')
    mockedAxios.post = vi.fn().mockResolvedValue({ data: share })
    const created = await createUserShare('bob', { type: 'root' })
    expect(mockedAxios.post).toHaveBeenCalledWith('/post/user-shares', {
      recipient: 'bob',
      subject: { type: 'root' }
    })
    expect(created.sharer).toBe('alice')
    expect(created.recipient).toBe('bob')
  })

  test('createUserShare posts an album subject with albumId', async () => {
    const { createUserShare } = await import('./userShares')
    mockedAxios.post = vi.fn().mockResolvedValue({
      data: {
        ...share,
        subject: { type: 'album', albumId: 'abc' }
      }
    })
    await createUserShare('bob', { type: 'album', albumId: 'abc' })
    expect(mockedAxios.post).toHaveBeenCalledWith('/post/user-shares', {
      recipient: 'bob',
      subject: { type: 'album', albumId: 'abc' }
    })
  })

  test('revokeUserShare deletes /delete/user-shares with recipient + subject body', async () => {
    const { revokeUserShare } = await import('./userShares')
    mockedAxios.delete = vi.fn().mockResolvedValue({ data: '' })
    await revokeUserShare('bob', { type: 'root' })
    expect(mockedAxios.delete).toHaveBeenCalledWith('/delete/user-shares', {
      data: { recipient: 'bob', subject: { type: 'root' } }
    })
  })

  test('listOutgoingUserShares / listIncomingUserShares hit their GET routes', async () => {
    const { listOutgoingUserShares, listIncomingUserShares } = await import('./userShares')
    mockedAxios.get = vi.fn().mockResolvedValue({ data: [] })
    await listOutgoingUserShares()
    expect(mockedAxios.get).toHaveBeenCalledWith('/get/user-shares/outgoing')
    await listIncomingUserShares()
    expect(mockedAxios.get).toHaveBeenCalledWith('/get/user-shares/incoming')
  })

  test('listAllUserShares hits the admin GET route', async () => {
    const { listAllUserShares } = await import('./userShares')
    mockedAxios.get = vi.fn().mockResolvedValue({ data: [] })
    await listAllUserShares()
    expect(mockedAxios.get).toHaveBeenCalledWith('/get/admin/user-shares')
  })

  test('adminDeleteUserShare deletes /delete/admin/user-shares with the full key', async () => {
    const { adminDeleteUserShare } = await import('./userShares')
    mockedAxios.delete = vi.fn().mockResolvedValue({ data: '' })
    await adminDeleteUserShare('alice', 'bob', { type: 'root' })
    expect(mockedAxios.delete).toHaveBeenCalledWith('/delete/admin/user-shares', {
      data: { sharer: 'alice', recipient: 'bob', subject: { type: 'root' } }
    })
  })
})
