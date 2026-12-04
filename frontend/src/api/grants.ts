import axios from 'axios'
import { z } from 'zod'

export const GrantSubjectSchema = z.union([
  z.object({ type: z.literal('root') }),
  z.object({ type: z.literal('album'), albumId: z.string() })
])

export type GrantSubject = z.infer<typeof GrantSubjectSchema>

export const PersonalGrantSchema = z.object({
  grantor: z.string(),
  grantee: z.string(),
  subject: GrantSubjectSchema,
  permission: z.literal('read')
})

export type PersonalGrant = z.infer<typeof PersonalGrantSchema>

/// Grant the caller's personal subject to `grantee` (read-only, v1).
/// The grantor is always the session caller — the body carries no
/// `grantor` field. A duplicate grant is an idempotent success.
export const createGrant = async (
  grantee: string,
  subject: GrantSubject
): Promise<PersonalGrant> => {
  const response = await axios.post('/post/grants', { grantee, subject })
  return PersonalGrantSchema.parse(response.data)
}

/// Revoke one of the caller's own grants. A non-grantor names no matching
/// row and answers 404 (no oracle).
export const revokeGrant = async (grantee: string, subject: GrantSubject): Promise<void> => {
  await axios.delete('/delete/grants', { data: { grantee, subject } })
}

/// Grants the caller issued (outgoing).
export const listOutgoingGrants = async (): Promise<PersonalGrant[]> => {
  const response = await axios.get('/get/grants/outgoing')
  return z.array(PersonalGrantSchema).parse(response.data)
}

/// Grants the caller holds (incoming).
export const listIncomingGrants = async (): Promise<PersonalGrant[]> => {
  const response = await axios.get('/get/grants/incoming')
  return z.array(PersonalGrantSchema).parse(response.data)
}

/// Every grant (admin cleanup view).
export const listAllGrants = async (): Promise<PersonalGrant[]> => {
  const response = await axios.get('/get/admin/grants')
  return z.array(PersonalGrantSchema).parse(response.data)
}

/// Delete any grant by its full key (admin cleanup). V1 grants carry no
/// adjustable permission, so delete is the only remediation.
export const adminDeleteGrant = async (
  grantor: string,
  grantee: string,
  subject: GrantSubject
): Promise<void> => {
  await axios.delete('/delete/admin/grants', { data: { grantor, grantee, subject } })
}
