import axios from 'axios'
import { z } from 'zod'

export const UserShareSubjectSchema = z.union([
  z.object({ type: z.literal('root') }),
  z.object({ type: z.literal('album'), albumId: z.string() })
])

export type UserShareSubject = z.infer<typeof UserShareSubjectSchema>

export const UserShareSchema = z.object({
  sharer: z.string(),
  recipient: z.string(),
  subject: UserShareSubjectSchema,
  permission: z.literal('read')
})

export type UserShare = z.infer<typeof UserShareSchema>

/// Share the caller's personal subject with `recipient` (read-only, v1).
/// The sharer is always the session caller — the body carries no `sharer`
/// field. A duplicate user share is an idempotent success.
export const createUserShare = async (
  recipient: string,
  subject: UserShareSubject
): Promise<UserShare> => {
  const response = await axios.post('/post/user-shares', { recipient, subject })
  return UserShareSchema.parse(response.data)
}

/// Revoke one of the caller's own user shares. A non-sharer names no
/// matching row and answers 404 (no oracle).
export const revokeUserShare = async (
  recipient: string,
  subject: UserShareSubject
): Promise<void> => {
  await axios.delete('/delete/user-shares', { data: { recipient, subject } })
}

/// User shares the caller issued (outgoing).
export const listOutgoingUserShares = async (): Promise<UserShare[]> => {
  const response = await axios.get('/get/user-shares/outgoing')
  return z.array(UserShareSchema).parse(response.data)
}

/// User shares the caller holds (incoming). Inbound browsing is served by the
/// granted roots in My Albums; this endpoint backs diagnostics only.
export const listIncomingUserShares = async (): Promise<UserShare[]> => {
  const response = await axios.get('/get/user-shares/incoming')
  return z.array(UserShareSchema).parse(response.data)
}

/// Every user share (admin cleanup view).
export const listAllUserShares = async (): Promise<UserShare[]> => {
  const response = await axios.get('/get/admin/user-shares')
  return z.array(UserShareSchema).parse(response.data)
}

/// Delete any user share by its full key (admin cleanup). V1 user shares
/// carry no adjustable permission, so delete is the only remediation.
export const adminDeleteUserShare = async (
  sharer: string,
  recipient: string,
  subject: UserShareSubject
): Promise<void> => {
  await axios.delete('/delete/admin/user-shares', {
    data: { sharer, recipient, subject }
  })
}
