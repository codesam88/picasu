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

describe('grants api', () => {
  test('createGrant posts grantee + root subject to /post/grants', async () => {
    const { createGrant } = await import('./grants')
    mockedAxios.post = vi.fn().mockResolvedValue({
      data: {
        grantor: 'alice',
        grantee: 'bob',
        subject: { type: 'root' },
        permission: 'read'
      }
    })
    const grant = await createGrant('bob', { type: 'root' })
    expect(mockedAxios.post).toHaveBeenCalledWith('/post/grants', {
      grantee: 'bob',
      subject: { type: 'root' }
    })
    expect(grant.grantor).toBe('alice')
  })

  test('createGrant posts an album subject with albumId', async () => {
    const { createGrant } = await import('./grants')
    mockedAxios.post = vi.fn().mockResolvedValue({
      data: {
        grantor: 'alice',
        grantee: 'bob',
        subject: { type: 'album', albumId: 'abc' },
        permission: 'read'
      }
    })
    await createGrant('bob', { type: 'album', albumId: 'abc' })
    expect(mockedAxios.post).toHaveBeenCalledWith('/post/grants', {
      grantee: 'bob',
      subject: { type: 'album', albumId: 'abc' }
    })
  })

  test('revokeGrant deletes /delete/grants with grantee + subject body', async () => {
    const { revokeGrant } = await import('./grants')
    mockedAxios.delete = vi.fn().mockResolvedValue({ data: '' })
    await revokeGrant('bob', { type: 'root' })
    expect(mockedAxios.delete).toHaveBeenCalledWith('/delete/grants', {
      data: { grantee: 'bob', subject: { type: 'root' } }
    })
  })

  test('listOutgoingGrants / listIncomingGrants hit their GET routes', async () => {
    const { listOutgoingGrants, listIncomingGrants } = await import('./grants')
    mockedAxios.get = vi.fn().mockResolvedValue({ data: [] })
    await listOutgoingGrants()
    expect(mockedAxios.get).toHaveBeenCalledWith('/get/grants/outgoing')
    await listIncomingGrants()
    expect(mockedAxios.get).toHaveBeenCalledWith('/get/grants/incoming')
  })

  test('listAllGrants hits the admin GET route', async () => {
    const { listAllGrants } = await import('./grants')
    mockedAxios.get = vi.fn().mockResolvedValue({ data: [] })
    await listAllGrants()
    expect(mockedAxios.get).toHaveBeenCalledWith('/get/admin/grants')
  })

  test('adminDeleteGrant deletes /delete/admin/grants with the full key', async () => {
    const { adminDeleteGrant } = await import('./grants')
    mockedAxios.delete = vi.fn().mockResolvedValue({ data: '' })
    await adminDeleteGrant('alice', 'bob', { type: 'root' })
    expect(mockedAxios.delete).toHaveBeenCalledWith('/delete/admin/grants', {
      data: { grantor: 'alice', grantee: 'bob', subject: { type: 'root' } }
    })
  })

  test('ids-only user entries pass through listUsers for the picker free-type list', async () => {
    const { listUsers } = await import('./users')
    mockedAxios.get = vi.fn().mockResolvedValue({ data: [{ userId: 'bob' }] })
    await expect(listUsers()).resolves.toEqual([{ userId: 'bob' }])
  })
})
