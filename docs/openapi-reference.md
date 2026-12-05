---
title: picasu v0.1.0
language_tabs:
  - shell: Shell
  - http: HTTP
  - javascript: JavaScript
  - ruby: Ruby
  - python: Python
  - php: PHP
  - java: Java
  - go: Go
toc_footers: []
includes: []
search: true
highlight_theme: darkula
headingLevel: 2

---

<!-- Generator: Widdershins v4.0.1 -->

<h1 id="picasu">picasu v0.1.0</h1>

> Scroll down for code samples, example requests and responses. Select a
> language for code samples from the tabs above or the mobile navigation menu.

Self-hosted photo gallery API. This document is generated from the
`#[utoipa::path]` annotations in `backend/src/router`; see
`docs/openapi-generator.md`.

Web: <a href="https://github.com/codesam88/picasu">picasu</a> License: MIT

# Authentication

* API Key (album_id)
    - Parameter Name: **x-album-id**, in: header.

- HTTP Authentication, scheme: bearer

* API Key (cookie_jwt)
    - Parameter Name: **jwt**, in: cookie.

* API Key (share_id)
    - Parameter Name: **x-share-id**, in: header.

<h1 id="picasu-auth">auth</h1>

Authentication and token renewal

## Delete any user share (admin cleanup).

<a id="opIddelete_admin_user_share"></a>

> Code samples

```shell
# You can also use wget
curl -X DELETE /delete/admin/user-shares \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
DELETE /delete/admin/user-shares HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "recipient": "string",
  "sharer": "string",
  "subject": {
    "type": "root"
  }
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/delete/admin/user-shares',
{
  method: 'DELETE',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.delete '/delete/admin/user-shares',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.delete('/delete/admin/user-shares', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('DELETE','/delete/admin/user-shares', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/delete/admin/user-shares");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("DELETE");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("DELETE", "/delete/admin/user-shares", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`DELETE /delete/admin/user-shares`

Admin-only: a non-admin, share, or missing credential is denied at dispatch
with 401.

Errors: 400 invalid ids — 401 missing or invalid credentials, non-admin
caller, or share credentials — 404 no such user share — 405 read-only mode —
500 storage failure.

> Body parameter

```json
{
  "recipient": "string",
  "sharer": "string",
  "subject": {
    "type": "root"
  }
}
```

<h3 id="delete-any-user-share-(admin-cleanup).-parameters">Parameters</h3>

| Name | In   | Type                                                              | Required | Description |
| ---- | ---- | ----------------------------------------------------------------- | -------- | ----------- |
| body | body | [AdminDeleteUserShareRequest](#schemaadmindeleteusersharerequest) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="delete-any-user-share-(admin-cleanup).-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User share deleted                                                                         | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | No such user share                                                                         | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Revoke an invite token.

<a id="opIddelete_invite"></a>

> Code samples

```shell
# You can also use wget
curl -X DELETE /delete/invites/{invite_id} \
  -H 'Accept: application/json'

```

```http
DELETE /delete/invites/{invite_id} HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/delete/invites/{invite_id}',
{
  method: 'DELETE',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.delete '/delete/invites/{invite_id}',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.delete('/delete/invites/{invite_id}', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('DELETE','/delete/invites/{invite_id}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/delete/invites/{invite_id}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("DELETE");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("DELETE", "/delete/invites/{invite_id}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`DELETE /delete/invites/{invite_id}`

Admin-only. The invite's row is removed, so its token stops redeeming
immediately; a registration attempt afterwards answers 404. Ids come from
`GET /get/invites`.

Corner cases: Revoking an already-removed id is a 404, not a success — the
second caller cannot distinguish "revoked twice" from "never existed", which
leaks nothing.

Errors: 401 missing or invalid admin credentials — 404 unknown invite id — 405
read-only mode — 500 storage failure.

<h3 id="revoke-an-invite-token.-parameters">Parameters</h3>

| Name      | In   | Type   | Required | Description                             |
| --------- | ---- | ------ | -------- | --------------------------------------- |
| invite_id | path | string | true     | Invite id as listed by GET /get/invites |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="revoke-an-invite-token.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Invite revoked                                                                             | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown invite id                                                                          | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Revoke one of the caller's own user shares.

<a id="opIddelete_user_share"></a>

> Code samples

```shell
# You can also use wget
curl -X DELETE /delete/user-shares \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
DELETE /delete/user-shares HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "recipient": "string",
  "subject": {
    "type": "root"
  }
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/delete/user-shares',
{
  method: 'DELETE',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.delete '/delete/user-shares',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.delete('/delete/user-shares', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('DELETE','/delete/user-shares', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/delete/user-shares");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("DELETE");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("DELETE", "/delete/user-shares", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`DELETE /delete/user-shares`

Caller-keyed: only a row issued by the session caller can match, so a
non-sharer (or a nonexistent row) answers the same 404 — no oracle about other
users' user shares. A successful revoke bumps the recipient's user-shares
revision, killing their next prefetch and outstanding snapshots.

Errors: 400 invalid `recipient` — 401 missing or invalid credentials — 404 no
such user share of the caller — 405 read-only mode — 500 storage failure.

> Body parameter

```json
{
  "recipient": "string",
  "subject": {
    "type": "root"
  }
}
```

<h3 id="revoke-one-of-the-caller's-own-user-shares.-parameters">Parameters</h3>

| Name | In   | Type                                                    | Required | Description |
| ---- | ---- | ------------------------------------------------------- | -------- | ----------- |
| body | body | [RevokeUserShareRequest](#schemarevokeusersharerequest) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="revoke-one-of-the-caller's-own-user-shares.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User share revoked                                                                         | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | No such user share of the caller                                                           | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Delete a user account (admin remediation).

<a id="opIddelete_user_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X DELETE /delete/users/{user_id} \
  -H 'Accept: application/json'

```

```http
DELETE /delete/users/{user_id} HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/delete/users/{user_id}',
{
  method: 'DELETE',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.delete '/delete/users/{user_id}',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.delete('/delete/users/{user_id}', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('DELETE','/delete/users/{user_id}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/delete/users/{user_id}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("DELETE");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("DELETE", "/delete/users/{user_id}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`DELETE /delete/users/{user_id}`

Admin-only: a non-admin, share, or missing credential is denied at dispatch
with 401. The deletion refuses to leave zero admins; deleting the sole admin
is therefore impossible, while self-delete with another admin present
succeeds. The identity record (including its password hash) is removed in one
store write.

Requires re-authentication via the `X-Picasu-Password` header (403 when it is
missing or wrong). Refuses with 409 while the user still has personal photos.

Corner cases: Unknown `user_id` names no user. An invalid id (empty or over 64
chars) is a 400. Read-only mode refuses with 405.

Errors: 400 invalid `user_id` — 401 missing or invalid credentials, non-admin
caller, or share credentials — 403 missing or wrong re-authentication password
— 404 unknown `user_id` — 405 read-only mode — 409 deletion would leave zero
admins, or the user still has personal photos — 500 storage failure.

<h3 id="delete-a-user-account-(admin-remediation).-parameters">Parameters</h3>

| Name    | In   | Type   | Required | Description       |
| ------- | ---- | ------ | -------- | ----------------- |
| user_id | path | string | true     | User id to delete |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="delete-a-user-account-(admin-remediation).-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User deleted                                                                               | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown user id                                                                            | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 409    | [Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | Deletion would leave zero admins or user still has personal photos                         | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## List every user share (admin cleanup view, e.g. for disabled sharers).

<a id="opIdlist_all_user_shares_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/admin/user-shares \
  -H 'Accept: application/json'

```

```http
GET /get/admin/user-shares HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/admin/user-shares',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/admin/user-shares',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/admin/user-shares', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/admin/user-shares', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/admin/user-shares");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/admin/user-shares", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/admin/user-shares`

Admin-only: a non-admin, share, or missing credential is denied at dispatch
with 401.

Errors: 401 missing or invalid credentials, non-admin caller, or share
credentials — 500 storage failure.

> Example responses

> 200 Response

```json
[
  {
    "permission": "read",
    "recipient": "string",
    "sharer": "string",
    "subject": {
      "type": "root"
    }
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="list-every-user-share-(admin-cleanup-view,-e.g.-for-disabled-sharers).-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | All user shares                                                                            | Inline                                      |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="list-every-user-share-(admin-cleanup-view,-e.g.-for-disabled-sharers).-responseschema">Response Schema</h3>

Status Code **200**

| Name         | Type                                              | Required | Restrictions | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| ------------ | ------------------------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| *anonymous*  | [[UserShare](#schemausershare)]                   | false    | none         | [A durable read permission from `sharer` to `recipient`.]                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| » permission | [UserSharePermission](#schemausersharepermission) | true     | none         | Access a user share conveys. V1 has exactly one value; a stored write<br>permission cannot be decoded, so it cannot be created or revived.                                                                                                                                                                                                                                                                                                                                                                                                               |
| » recipient  | string                                            | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| » sharer     | string                                            | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| » subject    | any                                               | true     | none         | What a user share covers. `Album` carries the stable dir-album id, never a<br>path.<br><br>The wire form is adjacently tagged (`{"type": "root"}` /<br>`{"type": "album", "albumId": "<id>"}`): the same shape the user-share<br>routes accept and return, so request and response never diverge. Rows<br>written before the unification (external tagging and/or the old<br>`grantor`/`grantee` key names) are still readable through the legacy<br>fallback in `storage::user_shares::decode_user_share`; new rows are always<br>written in this form. |

*oneOf*

| Name           | Type   | Required | Restrictions | Description |
| -------------- | ------ | -------- | ------------ | ----------- |
| »» *anonymous* | object | false    | none         | none        |
| »»» type       | string | true     | none         | none        |

*xor*

| Name           | Type   | Required | Restrictions | Description |
| -------------- | ------ | -------- | ------------ | ----------- |
| »» *anonymous* | object | false    | none         | none        |
| »»» albumId    | string | true     | none         | none        |
| »»» type       | string | true     | none         | none        |

#### Enumerated Values

| Property   | Value |
| ---------- | ----- |
| permission | read  |
| type       | root  |
| type       | album |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## List invite tokens' metadata.

<a id="opIdlist_invites_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/invites \
  -H 'Accept: application/json'

```

```http
GET /get/invites HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/invites',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/invites',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/invites', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/invites', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/invites");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/invites", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/invites`

Admin-only. Returns every invite with its display `prefix`, creator, expiry
and — once redeemed — the `usedBy` user id. Tokens themselves are never
returned: `id` is the blake3 hash of the token (preimage-resistant and useless
as a bearer) and identifies the invite for
`DELETE /delete/invites/{invite_id}`.

Corner cases: A store that has never seen an invite returns an empty list
rather than an error.

Errors: 401 missing or invalid admin credentials — 500 storage failure.

> Example responses

> 200 Response

```json
[
  {
    "createdBy": "string",
    "expiresAt": 0,
    "id": "string",
    "prefix": "string",
    "usedBy": "string",
    "username": "string"
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="list-invite-tokens'-metadata.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Invite metadata, never tokens                                                              | Inline                                      |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="list-invite-tokens'-metadata.-responseschema">Response Schema</h3>

Status Code **200**

| Name        | Type                              | Required | Restrictions | Description                                                                                                            |
| ----------- | --------------------------------- | -------- | ------------ | ---------------------------------------------------------------------------------------------------------------------- |
| *anonymous* | [[InviteView](#schemainviteview)] | false    | none         | [Listing view of an invite: the stored metadata plus the row id (the<br>token hash). Never contains the token itself.] |
| » createdBy | string                            | true     | none         | none                                                                                                                   |
| » expiresAt | integer,null(int64)               | false    | none         | none                                                                                                                   |
| » id        | string                            | true     | none         | Row id — blake3 hash hex of the token; identifies the invite for<br>revoke. Preimage-resistant, useless as a token.    |
| » prefix    | string                            | true     | none         | none                                                                                                                   |
| » usedBy    | string,null                       | false    | none         | none                                                                                                                   |
| » username  | string,null                       | false    | none         | none                                                                                                                   |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Report the invite creation limits the admin console enforces.

<a id="opIdinvite_limits_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/invites/limits \
  -H 'Accept: application/json'

```

```http
GET /get/invites/limits HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/invites/limits',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/invites/limits',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/invites/limits', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/invites/limits', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/invites/limits");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/invites/limits", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/invites/limits`

Admin-only. The console fetches this when building the invite panel so the
client-side expiry parser validates against the same bound the server
enforces, instead of hard-coding policy.

Errors: 401 missing or invalid admin credentials.

> Example responses

> 200 Response

```json
{
  "maxExpiryHours": 0
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="report-the-invite-creation-limits-the-admin-console-enforces.-responses">Responses</h3>

| Status | Meaning                                                         | Description                                                                                | Schema                                      |
| ------ | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)         | Invite creation limits                                                                     | [InviteLimits](#schemainvitelimits)         |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Read the caller's own identity from the user store.

<a id="opIdget_self_profile_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/self/profile \
  -H 'Accept: application/json'

```

```http
GET /get/self/profile HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/self/profile',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/self/profile',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/self/profile', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/self/profile', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/self/profile");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/self/profile", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/self/profile`

Any logged-in user may call this; share tokens are rejected by `GuardUser`.
Reading is allowed while read-only mode is on.

Errors: 401 missing/invalid session or share token; 403 no enrolled users; 404
unknown user; 500 storage failure.

> Example responses

> 200 Response

```json
{
  "settings": {},
  "user": {
    "admin": true,
    "home": "string",
    "userId": "string"
  }
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="read-the-caller's-own-identity-from-the-user-store.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                            |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Self profile                                                                               | [SelfProfileResponse](#schemaselfprofileresponse) |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody)       |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                              |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | None                                              |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                              |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Report anonymous enrollment state for boot routing.

<a id="opIdserver_info_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/server-info \
  -H 'Accept: application/json'

```

```http
GET /get/server-info HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/server-info',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/server-info',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/server-info', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/server-info', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/server-info");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/server-info", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/server-info`

Answers without credentials in every install state so the login and register
pages can route before any session exists: `enrolled` is true once any user
row exists, `enrollmentOpen` is true only on an empty store with the bootstrap
flag set, and `captcha` is always null for now.

Corner cases: the shape is fixed to exactly `enrolled`, `enrollmentOpen` and
`captcha` — no user rows or secrets are ever included. The response carries
`Cache-Control: no-store` because enrollment state flips on first registration
and must never be served stale.

Errors: 500 storage failure.

> Example responses

> 200 Response

```json
{
  "captcha": {},
  "enrolled": true,
  "enrollmentOpen": true
}
```

<h3 id="report-anonymous-enrollment-state-for-boot-routing.-responses">Responses</h3>

| Status | Meaning                                                                    | Description      | Schema                          |
| ------ | -------------------------------------------------------------------------- | ---------------- | ------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Enrollment state | [ServerInfo](#schemaserverinfo) |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error   | None                            |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
None
</aside>

## List the user shares the caller holds (incoming).

<a id="opIdlist_incoming_user_shares"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/user-shares/incoming \
  -H 'Accept: application/json'

```

```http
GET /get/user-shares/incoming HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/user-shares/incoming',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/user-shares/incoming',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/user-shares/incoming', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/user-shares/incoming', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/user-shares/incoming");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/user-shares/incoming", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/user-shares/incoming`

Errors: 401 missing or invalid credentials — 500 storage failure.

> Example responses

> 200 Response

```json
[
  {
    "permission": "read",
    "recipient": "string",
    "sharer": "string",
    "subject": {
      "type": "root"
    }
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="list-the-user-shares-the-caller-holds-(incoming).-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User shares held by the caller                                                             | Inline                                      |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="list-the-user-shares-the-caller-holds-(incoming).-responseschema">Response Schema</h3>

Status Code **200**

| Name         | Type                                              | Required | Restrictions | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| ------------ | ------------------------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| *anonymous*  | [[UserShare](#schemausershare)]                   | false    | none         | [A durable read permission from `sharer` to `recipient`.]                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| » permission | [UserSharePermission](#schemausersharepermission) | true     | none         | Access a user share conveys. V1 has exactly one value; a stored write<br>permission cannot be decoded, so it cannot be created or revived.                                                                                                                                                                                                                                                                                                                                                                                                               |
| » recipient  | string                                            | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| » sharer     | string                                            | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| » subject    | any                                               | true     | none         | What a user share covers. `Album` carries the stable dir-album id, never a<br>path.<br><br>The wire form is adjacently tagged (`{"type": "root"}` /<br>`{"type": "album", "albumId": "<id>"}`): the same shape the user-share<br>routes accept and return, so request and response never diverge. Rows<br>written before the unification (external tagging and/or the old<br>`grantor`/`grantee` key names) are still readable through the legacy<br>fallback in `storage::user_shares::decode_user_share`; new rows are always<br>written in this form. |

*oneOf*

| Name           | Type   | Required | Restrictions | Description |
| -------------- | ------ | -------- | ------------ | ----------- |
| »» *anonymous* | object | false    | none         | none        |
| »»» type       | string | true     | none         | none        |

*xor*

| Name           | Type   | Required | Restrictions | Description |
| -------------- | ------ | -------- | ------------ | ----------- |
| »» *anonymous* | object | false    | none         | none        |
| »»» albumId    | string | true     | none         | none        |
| »»» type       | string | true     | none         | none        |

#### Enumerated Values

| Property   | Value |
| ---------- | ----- |
| permission | read  |
| type       | root  |
| type       | album |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## List the user shares the caller issued (outgoing).

<a id="opIdlist_outgoing_user_shares"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/user-shares/outgoing \
  -H 'Accept: application/json'

```

```http
GET /get/user-shares/outgoing HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/user-shares/outgoing',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/user-shares/outgoing',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/user-shares/outgoing', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/user-shares/outgoing', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/user-shares/outgoing");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/user-shares/outgoing", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/user-shares/outgoing`

Errors: 401 missing or invalid credentials — 500 storage failure.

> Example responses

> 200 Response

```json
[
  {
    "permission": "read",
    "recipient": "string",
    "sharer": "string",
    "subject": {
      "type": "root"
    }
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="list-the-user-shares-the-caller-issued-(outgoing).-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User shares issued by the caller                                                           | Inline                                      |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="list-the-user-shares-the-caller-issued-(outgoing).-responseschema">Response Schema</h3>

Status Code **200**

| Name         | Type                                              | Required | Restrictions | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| ------------ | ------------------------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| *anonymous*  | [[UserShare](#schemausershare)]                   | false    | none         | [A durable read permission from `sharer` to `recipient`.]                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| » permission | [UserSharePermission](#schemausersharepermission) | true     | none         | Access a user share conveys. V1 has exactly one value; a stored write<br>permission cannot be decoded, so it cannot be created or revived.                                                                                                                                                                                                                                                                                                                                                                                                               |
| » recipient  | string                                            | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| » sharer     | string                                            | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| » subject    | any                                               | true     | none         | What a user share covers. `Album` carries the stable dir-album id, never a<br>path.<br><br>The wire form is adjacently tagged (`{"type": "root"}` /<br>`{"type": "album", "albumId": "<id>"}`): the same shape the user-share<br>routes accept and return, so request and response never diverge. Rows<br>written before the unification (external tagging and/or the old<br>`grantor`/`grantee` key names) are still readable through the legacy<br>fallback in `storage::user_shares::decode_user_share`; new rows are always<br>written in this form. |

*oneOf*

| Name           | Type   | Required | Restrictions | Description |
| -------------- | ------ | -------- | ------------ | ----------- |
| »» *anonymous* | object | false    | none         | none        |
| »»» type       | string | true     | none         | none        |

*xor*

| Name           | Type   | Required | Restrictions | Description |
| -------------- | ------ | -------- | ------------ | ----------- |
| »» *anonymous* | object | false    | none         | none        |
| »»» albumId    | string | true     | none         | none        |
| »»» type       | string | true     | none         | none        |

#### Enumerated Values

| Property   | Value |
| ---------- | ----- |
| permission | read  |
| type       | root  |
| type       | album |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## List all users ordered by id, role-filtered by the caller.

<a id="opIdlist_users_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/users \
  -H 'Accept: application/json'

```

```http
GET /get/users HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/users',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/users',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/users', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/users', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/users");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/users", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/users`

An admin receives the full `{userId, admin, disabled, sharesEnabled}` record
per user; any other session receives `{userId}` only.

Password hashes are never exported. Share tokens are rejected with 401. An
empty store refuses with the window-aware enrollment hint (401 in all states);
enrollment state is served by GET /get/server-info.

Errors: 401 missing or invalid session, share token, or empty store — 500
storage failure.

> Example responses

> 200 Response

```json
[
  {
    "admin": true,
    "disabled": true,
    "sharesEnabled": true,
    "userId": "string"
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="list-all-users-ordered-by-id,-role-filtered-by-the-caller.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User list (admin: full entries; non-admin: userId only)                                    | Inline                                      |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="list-all-users-ordered-by-id,-role-filtered-by-the-caller.-responseschema">Response Schema</h3>

Status Code **200**

| Name            | Type                                    | Required | Restrictions | Description                                                                                                                                      |
| --------------- | --------------------------------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| *anonymous*     | [[UserListEntry](#schemauserlistentry)] | false    | none         | [One entry of `GET /get/users`. An admin caller receives the full record;<br>a non-admin caller receives `userId` only (role-filtered listing).] |
| » admin         | boolean                                 | false    | none         | none                                                                                                                                             |
| » disabled      | boolean                                 | false    | none         | none                                                                                                                                             |
| » sharesEnabled | boolean                                 | false    | none         | none                                                                                                                                             |
| » userId        | string                                  | true     | none         | none                                                                                                                                             |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Create a single-use invite token.

<a id="opIdcreate_invite_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/invites \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
POST /post/invites HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "expiresInHours": 0,
  "username": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/post/invites',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.post '/post/invites',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.post('/post/invites', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/invites', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/invites");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/invites", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/invites`

Admin-only. The `token` field is shown exactly once: only its blake3 hash is
stored, so the value cannot be retrieved again — the admin distributes it out
of band (for example as `${origin}/register?invite=${token}`). Expiry is
required, in hours (`0` never expires — pass 168 for the conventional 7-day
lifetime); the invite redeems once, for a single registration.

Corner cases: Creating an invite requires a live admin session, so on an empty
store invites are created only after the first bootstrap. Listing, expiry, use
and revoke are handled by `GET /get/invites` and
`DELETE /delete/invites/{invite_id}`. An optional `username` binds the invite
to that user id (403 on mismatch at redeem).

Errors: 400 negative or over-limit `expiresInHours` (max one year) or invalid
`username` — 401 missing or invalid admin credentials — 405 read-only mode —
500 storage failure.

> Body parameter

```json
{
  "expiresInHours": 0,
  "username": "string"
}
```

<h3 id="create-a-single-use-invite-token.-parameters">Parameters</h3>

| Name | In   | Type                                              | Required | Description |
| ---- | ---- | ------------------------------------------------- | -------- | ----------- |
| body | body | [CreateInviteRequest](#schemacreateinviterequest) | true     | none        |

> Example responses

> 200 Response

```json
{
  "invite": {
    "createdBy": "string",
    "expiresAt": 0,
    "id": "string",
    "prefix": "string",
    "usedBy": "string",
    "username": "string"
  },
  "token": "string"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="create-a-single-use-invite-token.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                              |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | --------------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Invite created; token returned once                                                        | [CreateInviteResponse](#schemacreateinviteresponse) |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                                |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody)         |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                                |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                                |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                                |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Clear the session cookie.

<a id="opIdlogout"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/logout

```

```http
POST /post/logout HTTP/1.1

```

```javascript

fetch('/post/logout',
{
  method: 'POST'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.post '/post/logout',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.post('/post/logout')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/logout', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/logout");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/logout", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/logout`

`HttpOnly` cookies cannot be removed by page JS, so logout is a server round
trip. Idempotent: succeeds with or without a live session. The presented token
is revoked (filed in the revocation list until its expiry), so it stops
working even though it stays cryptographically valid; the cookie is always
cleared and the answer is always 204.

<h3 id="clear-the-session-cookie.-responses">Responses</h3>

| Status | Meaning                                                         | Description            | Schema |
| ------ | --------------------------------------------------------------- | ---------------------- | ------ |
| 204    | [No Content](https://tools.ietf.org/html/rfc7231#section-6.3.5) | Session cookie cleared | None   |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
None
</aside>

## Exchange an expired image-serving token for a freshly issued one.

<a id="opIdrenew_hash_token"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/renew-hash-token \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json' \
  -H 'Authorization: Bearer {access-token}'

```

```http
POST /post/renew-hash-token HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "expiredHashToken": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json',
  'Authorization':'Bearer {access-token}'
};

fetch('/post/renew-hash-token',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json',
  'Authorization' => 'Bearer {access-token}'
}

result = RestClient.post '/post/renew-hash-token',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json',
  'Authorization': 'Bearer {access-token}'
}

r = requests.post('/post/renew-hash-token', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
    'Authorization' => 'Bearer {access-token}',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/renew-hash-token', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/renew-hash-token");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
        "Authorization": []string{"Bearer {access-token}"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/renew-hash-token", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/renew-hash-token`

The submitted token is decoded with expiration checking disabled, so an
expired but correctly signed token is accepted. The returned token keeps the
original `hash`, `assetId` and `allowOriginal` claims and expires 300 seconds
after it is issued.

Corner cases: The request must also carry a valid, unexpired prefetch
timestamp bearer token, and the `timestamp` claim of the submitted token must
match it — renewing only extends the lifetime of the same snapshot.

Errors: 400 unusable request body — 401 unverifiable signature, mismatched
`timestamp`, or a missing or invalid timestamp bearer token — 500 internal
failure.

> Body parameter

```json
{
  "expiredHashToken": "string"
}
```

<h3 id="exchange-an-expired-image-serving-token-for-a-freshly-issued-one.-parameters">Parameters</h3>

| Name | In   | Type                                    | Required | Description |
| ---- | ---- | --------------------------------------- | -------- | ----------- |
| body | body | [RenewHashToken](#schemarenewhashtoken) | true     | none        |

> Example responses

> 200 Response

```json
{
  "token": "string"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="exchange-an-expired-image-serving-token-for-a-freshly-issued-one.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                              |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | --------------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Hash token renewed                                                                         | [RenewHashTokenReturn](#schemarenewhashtokenreturn) |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                                |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody)         |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                                |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                                |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                                |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
bearer_token
</aside>

## Exchange an expired prefetch timestamp token for a freshly issued one.

<a id="opIdrenew_timestamp_token"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/renew-timestamp-token \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json' \
  -H 'x-album-id: API_KEY' \
  -H 'x-share-id: API_KEY'

```

```http
POST /post/renew-timestamp-token HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "token": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json',
  'x-album-id':'API_KEY',
  'x-share-id':'API_KEY'
};

fetch('/post/renew-timestamp-token',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json',
  'x-album-id' => 'API_KEY',
  'x-share-id' => 'API_KEY'
}

result = RestClient.post '/post/renew-timestamp-token',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json',
  'x-album-id': 'API_KEY',
  'x-share-id': 'API_KEY'
}

r = requests.post('/post/renew-timestamp-token', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
    'x-album-id' => 'API_KEY',
    'x-share-id' => 'API_KEY',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/renew-timestamp-token', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/renew-timestamp-token");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
        "x-album-id": []string{"API_KEY"},
        "x-share-id": []string{"API_KEY"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/renew-timestamp-token", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/renew-timestamp-token`

Accepts share credentials (`x-album-id` + `x-share-id` headers or `albumId` +
`shareId` query parameters) or an admin JWT cookie. The submitted token is
decoded with expiration checking disabled and reissued with its original
snapshot `timestamp` and resolved share intact, expiring 300 seconds later.

A presenter may only renew a snapshot minted for themselves: a share presenter
renews only its own share's snapshot (share-pair equality), and a user
presenter renews only snapshots whose `caller` equals their user id. Admins
are not exempt. The embedded share is also re-resolved from the DB before
re-issue, so a share that has since been disabled or expired stops yielding
refreshed tokens.

Corner cases: Re-renewing keeps addressing the same snapshot, so only the
expiry changes and the underlying data is not re-read.

Errors: 400 only one of the share credential header or query pair given — 401
missing or invalid credentials, a token whose share differs from the
presenter's, an expired or removed embedded share, or an unverifiable token
signature — 500 internal failure.

> Body parameter

```json
{
  "token": "string"
}
```

<h3 id="exchange-an-expired-prefetch-timestamp-token-for-a-freshly-issued-one.-parameters">Parameters</h3>

| Name | In   | Type                                              | Required | Description |
| ---- | ---- | ------------------------------------------------- | -------- | ----------- |
| body | body | [RenewTimestampToken](#schemarenewtimestamptoken) | true     | none        |

> Example responses

> 200 Response

```json
{
  "token": "string"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="exchange-an-expired-prefetch-timestamp-token-for-a-freshly-issued-one.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                                        |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Timestamp token renewed                                                                    | [RenewTimestampTokenReturn](#schemarenewtimestamptokenreturn) |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                                          |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody)                   |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                                          |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                                          |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                                          |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
album_id & share_id, cookie_jwt
</aside>

## Share the caller-owned personal subject with `recipient` (read-only, v1).

<a id="opIdcreate_user_share_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/user-shares \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
POST /post/user-shares HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "recipient": "string",
  "subject": {
    "type": "root"
  }
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/post/user-shares',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.post '/post/user-shares',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.post('/post/user-shares', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/user-shares', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/user-shares");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/user-shares", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/user-shares`

The sharer is the session caller; the subject must resolve inside the caller's
own personal space (a root subject covers the caller's tree, an album subject
must name the caller's personal album). A duplicate user share is an
idempotent 200 with no revision bump.

Errors: 400 self-share or invalid `recipient` — 401 missing or invalid
credentials — 404 unknown `recipient`, missing album, or an album outside the
caller's personal tree (no oracle) — 405 read-only mode — 500 storage failure.

> Body parameter

```json
{
  "recipient": "string",
  "subject": {
    "type": "root"
  }
}
```

<h3 id="share-the-caller-owned-personal-subject-with-`recipient`-(read-only,-v1).-parameters">Parameters</h3>

| Name | In   | Type                                                    | Required | Description |
| ---- | ---- | ------------------------------------------------------- | -------- | ----------- |
| body | body | [CreateUserShareRequest](#schemacreateusersharerequest) | true     | none        |

> Example responses

> 200 Response

```json
{
  "permission": "read",
  "recipient": "string",
  "sharer": "string",
  "subject": {
    "type": "root"
  }
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="share-the-caller-owned-personal-subject-with-`recipient`-(read-only,-v1).-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | User share created (or already present)                                                    | [UserShare](#schemausershare)               |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown recipient or album outside the caller's tree                                       | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Sign in and issue the session cookie (`HttpOnly`).

<a id="opIdauthenticate"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/users/authenticate \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
POST /post/users/authenticate HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "password": "string",
  "userId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/post/users/authenticate',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.post '/post/users/authenticate',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.post('/post/users/authenticate', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/users/authenticate', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/users/authenticate");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/users/authenticate", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/users/authenticate`

A `{ userId, password }` object verifies against the user and password
stores. On success the JWT travels in a `Set-Cookie: jwt=...; HttpOnly;
SameSite=Strict; Path=/` response header — page JS never sees the token
— and the body carries only the session profile
`{ userId, admin }` for the client to display. Tokens are signed with
`authKey`, or with a secret generated once per process when `authKey`
is unset, so changing `authKey` invalidates every token issued under
the previous one.

Errors: 400 the login `userId` is empty or longer than 64 characters, or the
body does not parse as a login object — 401 unknown user or wrong password (on
an empty store every login is unknown: enrollment happens only via
`POST /post/users/bootstrap`) — 429 the attempt is throttled (`Retry-After`
carries the remaining ban seconds) — 500 internal error.

Brute-force throttle: before the KDF runs, every attempt reserves a slot and
then checks the IP-short, IP-long, and user-long buckets (see
[`crate::auth::rate_limit`]); while any bucket bans, a 429 is returned without
hashing. Evaluated failures record into all applicable buckets, a success
drops the username entry and clears the IP burst bucket (keeping IP-long
history), and throttled attempts are never recorded. The environment-only kill
switch `PICASU_RATE_LIMITS=false` (exact match) also bypasses the throttle —
for fuzzing runs — while the failure logging stays.

> Body parameter

```json
{
  "password": "string",
  "userId": "string"
}
```

<h3 id="sign-in-and-issue-the-session-cookie-(`httponly`).-parameters">Parameters</h3>

| Name | In   | Type                                | Required | Description |
| ---- | ---- | ----------------------------------- | -------- | ----------- |
| body | body | [LoginRequest](#schemaloginrequest) | true     | none        |

> Example responses

> 200 Response

```json
{
  "admin": true,
  "disabled": true,
  "sharesEnabled": true,
  "userId": "string"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="sign-in-and-issue-the-session-cookie-(`httponly`).-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Session profile; JWT in HttpOnly Set-Cookie                                                | [UserSummary](#schemausersummary)           |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 429    | [Too Many Requests](https://tools.ietf.org/html/rfc6585#section-4)         | Too many login attempts; see Retry-After                                                   | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
None
</aside>

## Enroll the first administrator.

<a id="opIdbootstrap_admin_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/users/bootstrap \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
POST /post/users/bootstrap HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "password": "string",
  "userId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/post/users/bootstrap',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.post '/post/users/bootstrap',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.post('/post/users/bootstrap', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/users/bootstrap', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/users/bootstrap");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/users/bootstrap", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/users/bootstrap`

The only online admin-granting path. Open only while the user store is empty
**and `--bootstrap-admin` is set**; the created user is forced to
`admin: true`. Closed by default: with the flag off an empty store rejects
with the same 401 as every other guarded surface, and once any user exists the
window stays shut (further users come from `POST /post/users/register`; role
changes from `PUT /put/users/admin`).

Corner cases: The password is trimmed before hashing.

Errors: 400 invalid `userId` or password violating the policy — 401 the
bootstrap window is closed (flag off, or the store is non-empty) — 405
read-only mode — 409 `userId` already exists — 500 storage failure.

> Body parameter

```json
{
  "password": "string",
  "userId": "string"
}
```

<h3 id="enroll-the-first-administrator.-parameters">Parameters</h3>

| Name | In   | Type                                        | Required | Description |
| ---- | ---- | ------------------------------------------- | -------- | ----------- |
| body | body | [BootstrapRequest](#schemabootstraprequest) | true     | none        |

> Example responses

> 200 Response

```json
{
  "admin": true,
  "disabled": true,
  "sharesEnabled": true,
  "userId": "string"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="enroll-the-first-administrator.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | First administrator enrolled                                                               | [UserSummary](#schemausersummary)           |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 409    | [Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | User already exists                                                                        | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Register a new user account.

<a id="opIdregister_user_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/users/register \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
POST /post/users/register HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "invite": "string",
  "password": "string",
  "userId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/post/users/register',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.post '/post/users/register',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.post('/post/users/register', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/users/register', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/users/register");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/users/register", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/users/register`

Public route (no auth guard) behind the read-only guard. Three gates, in
order: a valid admin session registers without an invite; with
`allowRegistration` on, anyone registers without an invite; otherwise a valid,
unexpired, unused invite is required. Non-admin sessions count as anonymous
for gating. The account is always created with `admin: false` —
`POST /post/users/bootstrap` (flag ∧ empty store) is the only online
admin-granting path. While an invite is not needed (admin session or open
knob), an `invite` in the body is ignored: it neither fails nor gets burned.

Corner cases: The password is trimmed once and must satisfy the default policy
(see `auth::password::check_strength`); an empty `invite` string counts as
absent. Invite redemption marks the token used and inserts the user record in
one transaction, so a failed request never half-consumes an invite. An invite
may be bound to a `username` at creation; redemption then requires that same
id.

Errors: 400 invalid `userId` or password violating the policy — 403
registration disabled (no invite), invite expired, or invite username mismatch
— 404 unknown or revoked invite token — 405 read-only mode — 409 `userId`
already exists or invite already used — 500 storage failure.

> Body parameter

```json
{
  "invite": "string",
  "password": "string",
  "userId": "string"
}
```

<h3 id="register-a-new-user-account.-parameters">Parameters</h3>

| Name | In   | Type                                      | Required | Description |
| ---- | ---- | ----------------------------------------- | -------- | ----------- |
| body | body | [RegisterRequest](#schemaregisterrequest) | true     | none        |

> Example responses

> 200 Response

```json
{
  "admin": true,
  "disabled": true,
  "sharesEnabled": true,
  "userId": "string"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="register-a-new-user-account.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Account registered (non-admin)                                                             | [UserSummary](#schemausersummary)           |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Registration disabled or invite expired                                                    | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown or revoked invite token                                                            | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 409    | [Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | User already exists or invite already used                                                 | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Grant or revoke a user's admin role.

<a id="opIdset_user_admin_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/users/admin \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/users/admin HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "admin": true,
  "userId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/users/admin',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/users/admin',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/users/admin', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/users/admin', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/users/admin");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/users/admin", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/users/admin`

Admin-only: a non-admin, share, or missing credential is denied at dispatch
with 401. A change that would leave zero admins is refused, whether the target
is the caller or the sole other admin; self-demotion with another admin
present succeeds (transfer). No-op same-flag writes succeed without an audit
line.

Requires re-authentication via the `X-Picasu-Password` header (403 when it is
missing or wrong).

Corner cases: Unknown `userId` names no user. The caller id is read from the
dispatch-validated claims, never from the body.

Errors: 400 invalid `userId` — 401 missing or invalid credentials, non-admin
caller, or share credentials — 403 missing or wrong re-authentication password
— 404 unknown `userId` — 405 read-only mode — 409 demotion would leave zero
admins — 500 storage failure.

> Body parameter

```json
{
  "admin": true,
  "userId": "string"
}
```

<h3 id="grant-or-revoke-a-user's-admin-role.-parameters">Parameters</h3>

| Name | In   | Type                                              | Required | Description |
| ---- | ---- | ------------------------------------------------- | -------- | ----------- |
| body | body | [SetUserAdminRequest](#schemasetuseradminrequest) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="grant-or-revoke-a-user's-admin-role.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Admin role updated                                                                         | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 409    | [Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | Demotion would leave zero admins                                                           | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Lock or unlock a user account (admin-only).

<a id="opIdset_user_disabled_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/users/disabled \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/users/disabled HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "disabled": true,
  "userId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/users/disabled',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/users/disabled',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/users/disabled', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/users/disabled', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/users/disabled");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/users/disabled", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/users/disabled`

Locked accounts cannot log in and their outstanding sessions die; personal
data and shares are untouched, and re-enabling restores access with a fresh
login.

> Body parameter

```json
{
  "disabled": true,
  "userId": "string"
}
```

<h3 id="lock-or-unlock-a-user-account-(admin-only).-parameters">Parameters</h3>

| Name | In   | Type                                                    | Required | Description |
| ---- | ---- | ------------------------------------------------------- | -------- | ----------- |
| body | body | [SetUserDisabledRequest](#schemasetuserdisabledrequest) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="lock-or-unlock-a-user-account-(admin-only).-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Account disabled state updated                                                             | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 409    | [Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)              | Disabling would leave zero enabled admins                                                  | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Change a user's password.

<a id="opIdset_user_password_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/users/password \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/users/password HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "newPassword": "string",
  "oldPassword": "string",
  "userId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/users/password',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/users/password',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/users/password', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/users/password', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/users/password");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/users/password", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/users/password`

A self-change (target == caller) always requires the correct `oldPassword`,
admins included; an admin may set another user's password without the old one
(recovery path). A non-admin may only change their own. The new password is
trimmed and must satisfy the default password policy after trimming (length
floor/ceiling, blocklist, user-id and pattern rules — see
`auth::password::check_strength`).

Corner cases: Any authenticated user reaches this route (share tokens are
rejected); unauthenticated callers are denied at dispatch.

Requires re-authentication via the `X-Picasu-Password` header (403 when it is
missing or wrong).

Errors: 400 invalid `userId`, `newPassword` violating the password policy, or
a wrong/missing `oldPassword` on self-change — 403 non-admin targeting another
user — 404 unknown `userId` — 405 read-only mode — 500 storage failure. 401 is
the `GuardUser` cookie guard rejecting an unauthenticated or sessionless
caller, or this route revoking the session after the (ip, jti) guess budget is
spent.

> Body parameter

```json
{
  "newPassword": "string",
  "oldPassword": "string",
  "userId": "string"
}
```

<h3 id="change-a-user's-password.-parameters">Parameters</h3>

| Name | In   | Type                                                    | Required | Description |
| ---- | ---- | ------------------------------------------------------- | -------- | ----------- |
| body | body | [SetUserPasswordRequest](#schemasetuserpasswordrequest) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="change-a-user's-password.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Password updated                                                                           | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input or wrong current password                                                    | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Set a user's sharing flag.

<a id="opIdset_user_sharing_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/users/sharing \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/users/sharing HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "enabled": true,
  "userId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/users/sharing',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/users/sharing',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/users/sharing', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/users/sharing', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/users/sharing");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/users/sharing", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/users/sharing`

Admin-only. Sharing is not a liveness property, so no zero-enabled-admin check
applies. A same-flag write is a no-op reporting success without an audit line.

Errors: 400 invalid `userId` — 401 missing or invalid credentials, non-admin
caller, or share credentials — 404 unknown `userId` — 405 read-only mode — 500
storage failure.

> Body parameter

```json
{
  "enabled": true,
  "userId": "string"
}
```

<h3 id="set-a-user's-sharing-flag.-parameters">Parameters</h3>

| Name | In   | Type                                                  | Required | Description |
| ---- | ---- | ----------------------------------------------------- | -------- | ----------- |
| body | body | [SetUserSharingRequest](#schemasetusersharingrequest) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="set-a-user's-sharing-flag.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Account sharing state updated                                                              | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | User not found                                                                             | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

<h1 id="picasu-albums">albums</h1>

Albums and shares: creation, assignment, covers, titles, descriptions, share
links

## List every album the metadata tree knows.

<a id="opIdget_albums"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/get-albums \
  -H 'Accept: application/json'

```

```http
GET /get/get-albums HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/get-albums',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/get-albums',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/get-albums', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/get-albums', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/get-albums");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/get-albums", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/get-albums`

Returns one entry per album with `albumId`, `albumName`, the album's
`shareList` share definitions, `dirPath` and `parentAlbumId`.

Corner cases: `dirPath` is reported relative to the configured `imagePath` (or
`users_home` for personal albums); albums outside both roots have a null
`dirPath` so no host absolute path crosses the API. `parentAlbumId` names the
direct parent directory album and is `null` for top-level dir albums and all
manually created albums. Share entries carry `hasPassword` presence only — the
stored password is never returned by an album read. Each album's `shareList`
is scoped to the caller: only shares they created are listed (see
[`crate::storage::db::share_visible_to`]). A foreign personal album appears
only while a read user share is live, marked by `grantedBy`; unshared foreign
albums are omitted. Each sharer with at least one such granted row also gets
one virtual grantor root (`albumId` prefixed with [`VIRTUAL_GRANTOR_PREFIX`])
unless the sharer's real root is already listed; the virtual id resolves in no
album lookup and grants no access.

Errors: 401 missing, invalid or share-role session — 403 no enrolled users —
500 storage failure.

> Example responses

> 200 Response

```json
[
  {
    "albumId": "string",
    "albumName": "string",
    "dirPath": "string",
    "grantedBy": "string",
    "owner": "string",
    "parentAlbumId": "string",
    "root": "string",
    "shareList": {
      "property1": {
        "description": "string",
        "exp": 0,
        "hasPassword": true,
        "keyFingerprint": "string",
        "showDownload": true,
        "showMetadata": true,
        "showUpload": true
      },
      "property2": {
        "description": "string",
        "exp": 0,
        "hasPassword": true,
        "keyFingerprint": "string",
        "showDownload": true,
        "showMetadata": true,
        "showUpload": true
      }
    }
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="list-every-album-the-metadata-tree-knows.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | List of albums                                                                             | Inline                                      |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="list-every-album-the-metadata-tree-knows.-responseschema">Response Schema</h3>

Status Code **200**

| Name                        | Type                            | Required | Restrictions | Description                                                                                                                                                       |
| --------------------------- | ------------------------------- | -------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| *anonymous*                 | [[AlbumInfo](#schemaalbuminfo)] | false    | none         | none                                                                                                                                                              |
| » albumId                   | string                          | true     | none         | none                                                                                                                                                              |
| » albumName                 | string,null                     | false    | none         | none                                                                                                                                                              |
| » dirPath                   | string,null                     | false    | none         | none                                                                                                                                                              |
| » grantedBy                 | string,null                     | false    | none         | Sharer id when this is a foreign personal album kept solely because<br>of a live read user share; `null` for the caller's own and global albums.                  |
| » owner                     | string,null                     | false    | none         | Owner user id for personal albums; `None` for global albums.                                                                                                      |
| » parentAlbumId             | string,null                     | false    | none         | Album ID of the direct parent directory album, or `None` for top-level<br>dir albums and all user-created albums.                                                 |
| » root                      | string,null                     | false    | none         | Root namespace of the album: `"global"` for the public tree or<br>`"personal"` for a per-user area. `None` when the album lives outside<br>both configured roots. |
| » shareList                 | object                          | true     | none         | none                                                                                                                                                              |
| »» **additionalProperties** | [ShareInfo](#schemashareinfo)   | false    | none         | One album's share entry as served to clients: the policy plus presence of<br>a password, never the secret itself.                                                 |
| »»» description             | string                          | true     | none         | none                                                                                                                                                              |
| »»» exp                     | integer(int64)                  | true     | none         | none                                                                                                                                                              |
| »»» hasPassword             | boolean                         | true     | none         | Whether a share password is configured; the stored secret never<br>leaves the backend through an album read.                                                      |
| »»» keyFingerprint          | string                          | true     | none         | Non-secret handle for the share (blake3 of the bearer token, first<br>16 hex chars). Listings never carry the bearer itself.                                      |
| »»» showDownload            | boolean                         | true     | none         | none                                                                                                                                                              |
| »»» showMetadata            | boolean                         | true     | none         | none                                                                                                                                                              |
| »»» showUpload              | boolean                         | true     | none         | none                                                                                                                                                              |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Reveal the bearer token for one of an album's shares.

<a id="opIdget_share_token"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/share/token?album_id=string&fingerprint=string \
  -H 'Accept: application/json'

```

```http
GET /get/share/token?album_id=string&fingerprint=string HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/share/token?album_id=string&fingerprint=string',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/share/token',
  params: {
  'album_id' => 'string',
'fingerprint' => 'string'
}, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/share/token', params={
  'album_id': 'string',  'fingerprint': 'string'
}, headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/share/token', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/share/token?album_id=string&fingerprint=string");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/share/token", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/share/token`

The album must be manageable by the caller — owned when personal, visible when
public (invisible or foreign-personal albums answer 404, same no-oracle canon
as the other share endpoints). The entry is then located by its non-secret
fingerprint; the bearer is returned only when the entry's `created_by` equals
the caller. Any other case — unknown fingerprint, foreign creator, including
an admin who did not create the share — answers 404 with the same message, so
existence is never disclosed to non-creators. Retrieval is logged at info
level without the token value.

<h3 id="reveal-the-bearer-token-for-one-of-an-album's-shares.-parameters">Parameters</h3>

| Name        | In    | Type   | Required | Description                                    |
| ----------- | ----- | ------ | -------- | ---------------------------------------------- |
| album_id    | query | string | true     | Album holding the share                        |
| fingerprint | query | string | true     | 16-char blake3 fingerprint of the share bearer |

> Example responses

> 200 Response

```json
{
  "token": "string"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="reveal-the-bearer-token-for-one-of-an-album's-shares.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Share bearer token                                                                         | [ShareTokenReturn](#schemasharetokenreturn) |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Create a subdirectory under a dir-album and register it as an album.

<a id="opIdcreate_dir_album"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/create_dir_album \
  -H 'Content-Type: application/json' \
  -H 'Accept: text/plain'

```

```http
POST /post/create_dir_album HTTP/1.1

Content-Type: application/json
Accept: text/plain

```

```javascript
const inputBody = '{
  "name": "string",
  "parentAlbumId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'text/plain'
};

fetch('/post/create_dir_album',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'text/plain'
}

result = RestClient.post '/post/create_dir_album',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'text/plain'
}

r = requests.post('/post/create_dir_album', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'text/plain',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/create_dir_album', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/create_dir_album");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"text/plain"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/create_dir_album", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/create_dir_album`

`name` is trimmed and must be a single path segment — no separator, no `.` or
`..`. The directory is created directly under the existing parent album's own
directory, registered as an album, and the parent album is refreshed before
the response returns.

Corner cases: The new album's ID is returned as a string. A failure after the
directory was created but before the album was registered leaves the empty
directory behind.

Errors: 400 unusable `name`, or a `parentAlbumId` that names no dir-album —
401 missing or invalid credentials — 405 read-only mode — 500 the directory
could not be created or the album not registered.

> Body parameter

```json
{
  "name": "string",
  "parentAlbumId": "string"
}
```

<h3 id="create-a-subdirectory-under-a-dir-album-and-register-it-as-an-album.-parameters">Parameters</h3>

| Name | In   | Type                                            | Required | Description |
| ---- | ---- | ----------------------------------------------- | -------- | ----------- |
| body | body | [CreateDirAlbumData](#schemacreatediralbumdata) | true     | none        |

> Example responses

> 200 Response

```
"string"
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="create-a-subdirectory-under-a-dir-album-and-register-it-as-an-album.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | New album ID                                                                               | string                                      |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Create a share for an album and return its generated id.

<a id="opIdcreate_share"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/create_share \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
POST /post/create_share HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "albumId": "string",
  "description": "string",
  "exp": 0,
  "password": "string",
  "showDownload": true,
  "showMetadata": true,
  "showUpload": true
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/post/create_share',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.post '/post/create_share',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.post('/post/create_share', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/create_share', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/create_share");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/create_share", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/create_share`

`albumId` must name an existing album row. The returned id is a freshly
generated 64-character lowercase alphanumeric string that becomes the album's
`shareList` key. `exp` is stored verbatim as unix seconds, where `0` marks a
share that never expires; `password`, `showMetadata`, `showDownload` and
`showUpload` are stored as posted and decide what later requests carrying the
share may do.

Corner cases: The id is generated, never supplied by the caller, so a second
share for the same album is a separate entry. Nothing is written unless the
album exists. The caller's user id is recorded as the share's owner in the
same transaction, which is what per-caller album listings filter on.

Errors: 400 unusable request body — 401 missing or invalid credentials — 404
`albumId` names no album — 405 read-only mode — 500 storage failure.

> Body parameter

```json
{
  "albumId": "string",
  "description": "string",
  "exp": 0,
  "password": "string",
  "showDownload": true,
  "showMetadata": true,
  "showUpload": true
}
```

<h3 id="create-a-share-for-an-album-and-return-its-generated-id.-parameters">Parameters</h3>

| Name | In   | Type                              | Required | Description |
| ---- | ---- | --------------------------------- | -------- | ----------- |
| body | body | [CreateShare](#schemacreateshare) | true     | none        |

> Example responses

> 200 Response

```json
{
  "fingerprint": "string",
  "link": "string"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="create-a-share-for-an-album-and-return-its-generated-id.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                            |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Share link created                                                                         | [CreateShareResponse](#schemacreateshareresponse) |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                              |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody)       |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                              |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Album not found                                                                            | None                                              |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                              |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                              |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                              |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Move one asset, or one album directory, into another album.

<a id="opIdassign_album"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/assign_album \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/assign_album HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "albumId": "string",
  "assetId": "string",
  "onConflict": "skip"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/assign_album',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/assign_album',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/assign_album', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/assign_album', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/assign_album");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/assign_album", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/assign_album`

`assetId` addresses the asset record and `albumId` the destination album,
whose directory is resolved from the album directory cache. Only the file at
the asset's own path moves, never hash-matched duplicates: the stored path and
album membership are rewritten to match, an album moves as its whole directory
tree with every descendant record's path rewritten, and a `.xmp` sidecar rides
along with the file. Album aggregates are maintained by deltas; the
query-cache version is bumped before the response returns, so the next
prefetch already reflects the move.

Corner cases: `onConflict` is required and has no default — `skip` leaves an
existing destination untouched and reports `skipped`, `rename` lands under a
suffixed name and reports `renamedFrom`, a plain move reports `moved`. An
asset already sitting in the destination directory reports `moved` without
anything being rewritten, and an album moved into itself or into one of its
own sub-albums is rejected. Compressed thumbnails and videos are keyed by
content hash, not by path, so no derivative moves or is invalidated.

Errors: 400 unknown asset or album id, a source path or album directory that
no longer exists, or a destination album that has no directory — 401 missing
or invalid credentials; share tokens are not accepted — 405 read-only mode —
500 storage failure.

> Body parameter

```json
{
  "albumId": "string",
  "assetId": "string",
  "onConflict": "skip"
}
```

<h3 id="move-one-asset,-or-one-album-directory,-into-another-album.-parameters">Parameters</h3>

| Name | In   | Type                                      | Required | Description |
| ---- | ---- | ----------------------------------------- | -------- | ----------- |
| body | body | [AssignAlbumData](#schemaassignalbumdata) | true     | none        |

> Example responses

> 200 Response

```json
{
  "outcome": "moved"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="move-one-asset,-or-one-album-directory,-into-another-album.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Item assigned to album                                                                     | [AssignResult](#schemaassignresult)         |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input or item not found                                                            | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Remove one share from an album.

<a id="opIddelete_share"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/delete_share \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/delete_share HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "albumId": "string",
  "shareId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/delete_share',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/delete_share',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/delete_share', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/delete_share', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/delete_share");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/delete_share", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/delete_share`

`albumId` names the album and `shareId` the entry to drop from its share list.
The removal is committed to the album's stored share list, no `.albuminfo.xmp`
sidecar is written, and the in-memory tree is rebuilt before the call returns.

Corner cases: removing a share that is not present, or addressing an `albumId`
that holds no album row, is a silent no-op that still answers 200 rather than
a 404.

Errors: 400 malformed body — 401 missing or invalid admin credentials; share
tokens are not accepted — 405 read-only mode — 500 storage failure.

> Body parameter

```json
{
  "albumId": "string",
  "shareId": "string"
}
```

<h3 id="remove-one-share-from-an-album.-parameters">Parameters</h3>

| Name | In   | Type                              | Required | Description |
| ---- | ---- | --------------------------------- | -------- | ----------- |
| body | body | [DeleteShare](#schemadeleteshare) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="remove-one-share-from-an-album.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Share deleted                                                                              | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Create or replace one of an album's share entries.

<a id="opIdedit_share"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/edit_share \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/edit_share HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "albumId": "string",
  "share": {
    "createdBy": "string",
    "description": "string",
    "exp": 0,
    "password": "string",
    "showDownload": true,
    "showMetadata": true,
    "showUpload": true,
    "url": "string"
  }
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/edit_share',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/edit_share',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/edit_share', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/edit_share', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/edit_share");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/edit_share", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/edit_share`

The submitted `share` object is stored under the key `share.url`, replacing
any entry already held under that key, so a share is edited by posting a
complete object. The password is the exception to the full replace: an absent
or `null` `password` keeps the stored secret, the empty string clears it, and
any other string sets it. The payload is never checked against the album, no
`.albuminfo.xmp` sidecar is written, and the in-memory tree is rebuilt before
the call returns.

Corner cases: an `albumId` that holds no album row is a silent no-op that
still answers 200.

Errors: 400 malformed body — 401 missing or invalid admin credentials; share
tokens are not accepted — 405 read-only mode — 500 storage failure.

> Body parameter

```json
{
  "albumId": "string",
  "share": {
    "createdBy": "string",
    "description": "string",
    "exp": 0,
    "password": "string",
    "showDownload": true,
    "showMetadata": true,
    "showUpload": true,
    "url": "string"
  }
}
```

<h3 id="create-or-replace-one-of-an-album's-share-entries.-parameters">Parameters</h3>

| Name | In   | Type                          | Required | Description |
| ---- | ---- | ----------------------------- | -------- | ----------- |
| body | body | [EditShare](#schemaeditshare) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="create-or-replace-one-of-an-album's-share-entries.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Share updated                                                                              | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Set the cover image of an album.

<a id="opIdset_album_cover"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/set_album_cover \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/set_album_cover HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "albumId": "string",
  "coverAssetId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/set_album_cover',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/set_album_cover',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/set_album_cover', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/set_album_cover', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/set_album_cover");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/set_album_cover", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/set_album_cover`

`albumId` must resolve to an album record and `coverAssetId` to an existing
record. The album's `cover` becomes `coverAssetId` and its `thumbhash` is
overwritten with the cover's, and the in-memory tree is rebuilt before the
call returns.

The new cover is persisted to the album's `.albuminfo.xmp` sidecar (as
`picasu:CoverAssetId`) via the shared sidecar-then-store contract, so it
survives a database rebuild. The cover's kind is never checked, so any asset
can serve as the cover.

Errors: 400 `albumId` names a media record — 401 missing or invalid
credentials; share tokens are not accepted — 404 `albumId` or `coverAssetId`
names no record — 405 read-only mode — 500 storage failure.

> Body parameter

```json
{
  "albumId": "string",
  "coverAssetId": "string"
}
```

<h3 id="set-the-cover-image-of-an-album.-parameters">Parameters</h3>

| Name | In   | Type                                  | Required | Description |
| ---- | ---- | ------------------------------------- | -------- | ----------- |
| body | body | [SetAlbumCover](#schemasetalbumcover) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="set-the-cover-image-of-an-album.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Album cover updated                                                                        | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Set the display title of an album.

<a id="opIdset_album_title"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/set_album_title \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/set_album_title HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "albumId": "string",
  "title": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/set_album_title',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/set_album_title',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/set_album_title', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/set_album_title', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/set_album_title");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/set_album_title", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/set_album_title`

`albumId` names the album to edit and `title` its new display title. Both the
raw display `title` and `custom_title`, the value written to the album's
`.albuminfo.xmp` sidecar, take the submitted value, and the in-memory tree is
rebuilt before the call returns.

Corner cases: `title: null` clears `custom_title` and falls `title` back to
the directory-derived default, so a cleared title leaves no empty string
behind.

Errors: 400 malformed body — 401 missing or invalid session — 403 no enrolled
user — 405 read-only mode — 500 storage failure.

> Body parameter

```json
{
  "albumId": "string",
  "title": "string"
}
```

<h3 id="set-the-display-title-of-an-album.-parameters">Parameters</h3>

| Name | In   | Type                                  | Required | Description |
| ---- | ---- | ------------------------------------- | -------- | ----------- |
| body | body | [SetAlbumTitle](#schemasetalbumtitle) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="set-the-display-title-of-an-album.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Album title updated                                                                        | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Set or clear the user-defined description of an asset.

<a id="opIdset_user_defined_description"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/set_user_defined_description \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/set_user_defined_description HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "description": "string",
  "index": 0,
  "timestamp": 0
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/set_user_defined_description',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/set_user_defined_description',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/set_user_defined_description', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/set_user_defined_description', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/set_user_defined_description");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/set_user_defined_description", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/set_user_defined_description`

`index` addresses the asset in the snapshot named by `timestamp`, and
`description` replaces the field: `null` clears it, other text is
NFC-normalized and filtered to valid XML characters. The value is written to
the asset's `.albuminfo.xmp` sidecar on a best-effort basis, persisted, and
the in-memory tree is rebuilt before the call returns. Share credentials
(`x-album-id` plus `x-share-id`, or `albumId` plus `shareId`) are accepted
alongside the admin JWT cookie.

Corner cases: an index whose asset record no longer exists is skipped and
still answers 200, and a failed sidecar write is logged rather than failing
the request.

Errors: 400 malformed body or unknown snapshot id — 401 missing or invalid
session — 403 no enrolled user — 405 read-only mode — 500 out-of-range index
or storage failure.

> Body parameter

```json
{
  "description": "string",
  "index": 0,
  "timestamp": 0
}
```

<h3 id="set-or-clear-the-user-defined-description-of-an-asset.-parameters">Parameters</h3>

| Name | In   | Type                                                          | Required | Description |
| ---- | ---- | ------------------------------------------------------------- | -------- | ----------- |
| body | body | [SetUserDefinedDescription](#schemasetuserdefineddescription) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="set-or-clear-the-user-defined-description-of-an-asset.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Description updated                                                                        | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

<h1 id="picasu-assets">assets</h1>

Per-asset metadata and editing: flags, rating, tags, rotation, thumbnails,
deletion

## Delete the listed assets: files, sidecars and metadata rows are removed.

<a id="opIddelete_data"></a>

> Code samples

```shell
# You can also use wget
curl -X DELETE /delete/delete-data \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
DELETE /delete/delete-data HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "assetIds": [
    "string"
  ],
  "timestamp": 0
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/delete/delete-data',
{
  method: 'DELETE',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.delete '/delete/delete-data',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.delete('/delete/delete-data', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('DELETE','/delete/delete-data', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/delete/delete-data");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("DELETE");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("DELETE", "/delete/delete-data", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`DELETE /delete/delete-data`

`assetIds` are resolved by asset ID; each entry's file and `.xmp` sidecar are
removed from disk and its metadata row is dropped. Album aggregates are
maintained by deltas.

Corner cases: An empty `assetIds` is a 400. IDs are processed in order, so a
malformed or unresolvable ID aborts the request part-way and files already
removed by earlier entries stay deleted. Deleting an album also removes every
descendant asset, sidecar and directory below it, and a compressed thumbnail
is kept while another asset still references the same content hash.

Errors: 400 empty `assetIds`, or an ID that exceeds 64 bytes — 401 missing or
invalid credentials — 404 an ID names no asset — 405 read-only mode — 500
storage failure.

> Body parameter

```json
{
  "assetIds": [
    "string"
  ],
  "timestamp": 0
}
```

<h3 id="delete-the-listed-assets:-files,-sidecars-and-metadata-rows-are-removed.-parameters">Parameters</h3>

| Name | In   | Type                            | Required | Description |
| ---- | ---- | ------------------------------- | -------- | ----------- |
| body | body | [DeleteList](#schemadeletelist) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="delete-the-listed-assets:-files,-sidecars-and-metadata-rows-are-removed.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Data deleted                                                                               | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Asset not found                                                                            | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Serve the full metadata of a single asset.

<a id="opIdget_metadata"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/metadata/{asset_id}?timestamp=0 \
  -H 'Accept: application/json' \
  -H 'Authorization: Bearer {access-token}'

```

```http
GET /get/metadata/{asset_id}?timestamp=0 HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json',
  'Authorization':'Bearer {access-token}'
};

fetch('/get/metadata/{asset_id}?timestamp=0',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json',
  'Authorization' => 'Bearer {access-token}'
}

result = RestClient.get '/get/metadata/{asset_id}',
  params: {
  'timestamp' => 'integer(int64)'
}, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json',
  'Authorization': 'Bearer {access-token}'
}

r = requests.get('/get/metadata/{asset_id}', params={
  'timestamp': '0'
}, headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
    'Authorization' => 'Bearer {access-token}',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/metadata/{asset_id}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/metadata/{asset_id}?timestamp=0");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
        "Authorization": []string{"Bearer {access-token}"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/metadata/{asset_id}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/metadata/{asset_id}`

List rows carry only lean identity fields, so the detail view, sidebar and
edit prefill fetch the complete asset here. The wire shape is unchanged:
identity fields come from the asset's identity record, metadata fields from
its stored payload.

Corner cases: `timestamp` is required and must equal the prefetch token's
`timestamp` claim. When the token resolves to a share with
`show_metadata: false`, the metadata fields — including the stored path — are
cleared before responding, so a share that hides metadata cannot leak it here.
A share token may only read assets that belong to its own album; any other
`asset_id` answers 404, so the route does not reveal that the id exists.

Errors: 400 invalid `asset_id` — 401 missing, invalid, or mismatched prefetch
token — 404 unknown `asset_id` — 500 the asset record could not be composed.

<h3 id="serve-the-full-metadata-of-a-single-asset.-parameters">Parameters</h3>

| Name      | In    | Type           | Required | Description                                     |
| --------- | ----- | -------------- | -------- | ----------------------------------------------- |
| asset_id  | path  | string         | true     | Asset to read the full metadata for             |
| timestamp | query | integer(int64) | true     | Must equal the prefetch token's timestamp claim |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="serve-the-full-metadata-of-a-single-asset.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Full metadata record for the asset                                                         | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Unknown asset_id                                                                           | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
bearer_token
</aside>

## Set or clear the trash flag on the listed assets.

<a id="opIdedit_flags"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/edit_flags \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/edit_flags HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "indexArray": [
    0
  ],
  "isTrashed": true,
  "timestamp": 0
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/edit_flags',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/edit_flags',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/edit_flags', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/edit_flags', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/edit_flags");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/edit_flags", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/edit_flags`

`indexArray` addresses the assets in the snapshot named by `timestamp`, and a
sent `isTrashed` value lands on each asset's own record *and* on its XMP
sidecar as the `picasu:Trashed` marker: the record is a cache, so without the
marker a rebuild from the filesystem would bring trashed files back as normal
assets. A restore removes the marker. The sidecar is written before the
record, and a write that cannot land fails the request without storing
anything. Album aggregates are maintained by deltas in the same transaction.

Corner cases: the removed `isFavorite` and `isArchived` keys are still
accepted and ignored rather than rejected, and an absent `isTrashed` leaves
every flag as it was. An index whose asset record no longer exists is skipped
and still answers 200.

Errors: 400 malformed body or unknown snapshot id — 401 missing or invalid
credentials; share tokens are not accepted — 405 read-only mode — 500
out-of-range index or storage failure.

> Body parameter

```json
{
  "indexArray": [
    0
  ],
  "isTrashed": true,
  "timestamp": 0
}
```

<h3 id="set-or-clear-the-trash-flag-on-the-listed-assets.-parameters">Parameters</h3>

| Name | In   | Type                                  | Required | Description |
| ---- | ---- | ------------------------------------- | -------- | ----------- |
| body | body | [EditFlagsData](#schemaeditflagsdata) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="set-or-clear-the-trash-flag-on-the-listed-assets.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Flags updated                                                                              | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Rate the listed assets 0–5, or clear the rating.

<a id="opIdedit_rating"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/edit_rating \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/edit_rating HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "indexArray": [
    0
  ],
  "rating": 0,
  "timestamp": 0
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/edit_rating',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/edit_rating',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/edit_rating', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/edit_rating', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/edit_rating");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/edit_rating", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/edit_rating`

`indexArray` addresses the assets in the snapshot named by `timestamp`, and
`rating` carries 0–5 or `null` to clear. Each rating is written to the asset's
`.albuminfo.xmp` sidecar on a best-effort basis, persisted, and the in-memory
tree is rebuilt before the call returns.

Corner cases: a rating above 5 is rejected before any asset is touched, so one
bad value fails the whole batch. An index whose asset record no longer exists
is skipped and still answers 200, and a failed sidecar write is logged rather
than failing the request.

Errors: 400 `rating` above 5, malformed body, or unknown snapshot id — 401
missing or invalid credentials; share tokens are not accepted — 405 read-only
mode — 500 out-of-range index or storage failure.

> Body parameter

```json
{
  "indexArray": [
    0
  ],
  "rating": 0,
  "timestamp": 0
}
```

<h3 id="rate-the-listed-assets-0–5,-or-clear-the-rating.-parameters">Parameters</h3>

| Name | In   | Type                                    | Required | Description |
| ---- | ---- | --------------------------------------- | -------- | ----------- |
| body | body | [EditRatingData](#schemaeditratingdata) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="rate-the-listed-assets-0–5,-or-clear-the-rating.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Rating updated                                                                             | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Add and remove tags on the listed assets and return the resulting tag list.

<a id="opIdedit_tag"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/edit_tag \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/edit_tag HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "addTagsArray": [
    "string"
  ],
  "indexArray": [
    0
  ],
  "removeTagsArray": [
    "string"
  ],
  "timestamp": 0
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/edit_tag',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/edit_tag',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/edit_tag', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/edit_tag', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/edit_tag");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/edit_tag", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/edit_tag`

`indexArray` addresses the assets in the snapshot named by `timestamp`, and
additions and removals are applied per asset in list order after
NFC-normalization and filtering to valid XML characters. Each asset's
`.albuminfo.xmp` sidecar is rewritten on a best-effort basis, and the returned
list counts every tag over the whole metadata table, not only the edited
assets.

Corner cases: a tag that sanitizes to empty is skipped on add but still serves
as the removal key, and an index whose asset record no longer exists is
skipped and still answers 200.

Errors: 400 malformed body or unknown snapshot id — 401 missing or invalid
credentials; share tokens are not accepted — 405 read-only mode — 500
out-of-range index or storage failure.

> Body parameter

```json
{
  "addTagsArray": [
    "string"
  ],
  "indexArray": [
    0
  ],
  "removeTagsArray": [
    "string"
  ],
  "timestamp": 0
}
```

<h3 id="add-and-remove-tags-on-the-listed-assets-and-return-the-resulting-tag-list.-parameters">Parameters</h3>

| Name | In   | Type                                | Required | Description |
| ---- | ---- | ----------------------------------- | -------- | ----------- |
| body | body | [EditTagsData](#schemaedittagsdata) | true     | none        |

> Example responses

> 200 Response

```json
[
  {
    "number": 0,
    "tag": "string"
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="add-and-remove-tags-on-the-listed-assets-and-return-the-resulting-tag-list.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Tags updated                                                                               | Inline                                      |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="add-and-remove-tags-on-the-listed-assets-and-return-the-resulting-tag-list.-responseschema">Response Schema</h3>

Status Code **200**

| Name        | Type                        | Required | Restrictions | Description |
| ----------- | --------------------------- | -------- | ------------ | ----------- |
| *anonymous* | [[TagInfo](#schemataginfo)] | false    | none         | none        |
| » number    | integer                     | true     | none         | none        |
| » tag       | string                      | true     | none         | none        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Replace an asset's derivative tiers with an uploaded frame.

<a id="opIdregenerate_thumbnail_with_frame"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/regenerate-thumbnail-with-frame \
  -H 'Content-Type: multipart/form-data' \
  -H 'Accept: application/json'

```

```http
PUT /put/regenerate-thumbnail-with-frame HTTP/1.1

Content-Type: multipart/form-data
Accept: application/json

```

```javascript
const inputBody = '{}';
const headers = {
  'Content-Type':'multipart/form-data',
  'Accept':'application/json'
};

fetch('/put/regenerate-thumbnail-with-frame',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'multipart/form-data',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/regenerate-thumbnail-with-frame',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'multipart/form-data',
  'Accept': 'application/json'
}

r = requests.put('/put/regenerate-thumbnail-with-frame', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'multipart/form-data',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/regenerate-thumbnail-with-frame', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/regenerate-thumbnail-with-frame");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"multipart/form-data"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/regenerate-thumbnail-with-frame", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/regenerate-thumbnail-with-frame`

The multipart body carries the `asset_id` and the `frame` file. The frame is
decoded once and rendered into both content-addressed tiers,
`object/thumb/<hash[0..2]>/<hash>.jpg` and
`object/preview/<hash[0..2]>/<hash>.jpg`, overwriting whatever was there.
`thumbhash`, `phash` and `updatedAt` are recomputed from the frame and
flushed.

Corner cases: the record is looked up and write-gated before the frame is
rendered, so an unknown or unwritable id leaves the derivative files
untouched. The stored dimensions, EXIF and `.albuminfo.xmp` sidecar are left
untouched.

Errors: 400 malformed multipart body or an `asset_id` longer than 64 bytes —
401 missing or invalid credentials; share tokens are not accepted — 404
`asset_id` names no asset record — 405 read-only mode — 500 frame decode,
derivative write, or storage failure.

> Body parameter

```yaml
{}

```

<h3 id="replace-an-asset's-derivative-tiers-with-an-uploaded-frame.-parameters">Parameters</h3>

| Name | In   | Type   | Required | Description |
| ---- | ---- | ------ | -------- | ----------- |
| body | body | object | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="replace-an-asset's-derivative-tiers-with-an-uploaded-frame.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Thumbnail regenerated                                                                      | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Rotate an image 90° counter-clockwise and rebuild its derivatives.

<a id="opIdrotate_image"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/rotate-image \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/rotate-image HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "assetId": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/rotate-image',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/rotate-image',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/rotate-image', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/rotate-image', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/rotate-image");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/rotate-image", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/rotate-image`

The viewer preview is loaded, rotated and re-rendered into both the thumb and
preview tiers, `width` and `height` are swapped, and `thumbhash` and `phash`
are recomputed from the rotated image. The accumulated rotation (90°, 180°,
270°, then back to 0°) is persisted to the asset's XMP sidecar as
`picasu:Rotation`, which is the source of truth a later reindex reads to
reproduce this display state. Each parent album's `updatedAt` is bumped before
the records are flushed.

Corner cases: only the derived JPEGs are re-rendered — the original file and
its EXIF data are left as they were — so the rotation is a display-level
transform that accumulates across repeated calls. The original content hash is
not recomputed.

Errors: 400 an `asset_id` longer than 64 bytes, or an album or video — 401
missing or invalid credentials; share tokens are not accepted — 404 `asset_id`
names no asset record — 405 read-only mode — 500 decode, derivative write, XMP
sidecar write, or storage failure.

> Body parameter

```json
{
  "assetId": "string"
}
```

<h3 id="rotate-an-image-90°-counter-clockwise-and-rebuild-its-derivatives.-parameters">Parameters</h3>

| Name | In   | Type                                            | Required | Description |
| ---- | ---- | ----------------------------------------------- | -------- | ----------- |
| body | body | [RotateImageRequest](#schemarotateimagerequest) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="rotate-an-image-90°-counter-clockwise-and-rebuild-its-derivatives.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Image rotated                                                                              | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

<h1 id="picasu-config">config</h1>

Server configuration: read, write, password, export/import, path completion

## Full annotated view of every configuration field.

<a id="opIdget_admin_config_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/admin/config \
  -H 'Accept: application/json'

```

```http
GET /get/admin/config HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/admin/config',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/admin/config',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/admin/config', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/admin/config', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/admin/config");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/admin/config", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/admin/config`

Returns one entry per known field with its current value, tier (`host` vs
`runtime`), source (`env` vs `file`) and whether it is writable via the admin
API. Admin-only; reading is always allowed (no read-only guard).

Errors: 401 missing or invalid admin credentials.

> Example responses

> 200 Response

```json
[
  {
    "name": "string",
    "requiresRestart": true,
    "source": "string",
    "tier": "string",
    "value": null,
    "writable": true
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="full-annotated-view-of-every-configuration-field.-responses">Responses</h3>

| Status | Meaning                                                         | Description                                                                                | Schema                                      |
| ------ | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)         | Annotated configuration                                                                    | Inline                                      |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |

<h3 id="full-annotated-view-of-every-configuration-field.-responseschema">Response Schema</h3>

Status Code **200**

| Name              | Type                                          | Required | Restrictions | Description                                                                 |
| ----------------- | --------------------------------------------- | -------- | ------------ | --------------------------------------------------------------------------- |
| *anonymous*       | [[ConfigFieldEntry](#schemaconfigfieldentry)] | false    | none         | [One annotated configuration field as returned by `GET /get/admin/config`.] |
| » name            | string                                        | true     | none         | none                                                                        |
| » requiresRestart | boolean                                       | true     | none         | none                                                                        |
| » source          | string                                        | true     | none         | none                                                                        |
| » tier            | string                                        | true     | none         | none                                                                        |
| » value           | any                                           | true     | none         | The live value: scalars for every tier — the schema must not pin a type.    |
| » writable        | boolean                                       | true     | none         | none                                                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Export the runtime-tier configuration as a versioned envelope.

<a id="opIdget_admin_config_export_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/admin/config/export \
  -H 'Accept: application/json'

```

```http
GET /get/admin/config/export HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/admin/config/export',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/admin/config/export',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/admin/config/export', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/admin/config/export', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/admin/config/export");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/admin/config/export", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/admin/config/export`

Returns the writable runtime subset with a version and scope marker so backups
stay safe to store alongside the data. The signing key is never exported.
Admin-only.

Errors: 401 missing or invalid admin credentials.

> Example responses

> 200 Response

```json
{
  "config": {
    "allowRegistration": true,
    "autoRenameUploads": true,
    "fsNotifyWatcher": true,
    "maxUploadSize": 0,
    "normalizeUploadFilenames": true,
    "readOnlyMode": true,
    "uploadFolder": "string",
    "useClientTimestampInfo": true,
    "validateUploadContent": true
  },
  "scope": "string",
  "version": 0
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="export-the-runtime-tier-configuration-as-a-versioned-envelope.-responses">Responses</h3>

| Status | Meaning                                                         | Description                                                                                | Schema                                                        |
| ------ | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)         | Exported runtime configuration                                                             | [AdminConfigExportResponse](#schemaadminconfigexportresponse) |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody)                   |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Serve the client-visible server configuration.

<a id="opIdget_config_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/config \
  -H 'Accept: application/json' \
  -H 'x-album-id: API_KEY' \
  -H 'x-share-id: API_KEY'

```

```http
GET /get/config HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json',
  'x-album-id':'API_KEY',
  'x-share-id':'API_KEY'
};

fetch('/get/config',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json',
  'x-album-id' => 'API_KEY',
  'x-share-id' => 'API_KEY'
}

result = RestClient.get '/get/config',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json',
  'x-album-id': 'API_KEY',
  'x-share-id': 'API_KEY'
}

r = requests.get('/get/config', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
    'x-album-id' => 'API_KEY',
    'x-share-id' => 'API_KEY',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/config', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/config");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
        "x-album-id": []string{"API_KEY"},
        "x-share-id": []string{"API_KEY"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/config", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/config`

Returns the values a client needs to drive the other operations:
`uploadFolder` (relative to the image library root), `maxUploadSize`,
`readOnlyMode`, `fsNotifyWatcher`, `normalizeUploadFilenames`,
`autoRenameUploads`, `validateUploadContent`, `useClientTimestampInfo` and
`personalAlbumsEnabled` (boolean only — whether per-user personal areas are
enabled; the host path of the personal-users root is never served).

Corner cases: the host image path is never served here — it is a host-only
setting (env/file) surfaced to admins through `GET /get/admin/config`. The
signing key is never exposed in any form. `uploadFolder` is relative and
visible to every admitted caller, so the response carries no per-tier fields
at all and is identical for every credential that passes the gate.

Errors: 400 half-supplied share credentials or an id that is not an album —
401 no valid admin or share credentials.

> Example responses

> 200 Response

```json
{
  "autoRenameUploads": true,
  "fsNotifyWatcher": true,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "personalAlbumsEnabled": true,
  "readOnlyMode": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "validateUploadContent": true
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="serve-the-client-visible-server-configuration.-responses">Responses</h3>

| Status | Meaning                                                          | Description                                                                                | Schema                                      |
| ------ | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)          | Public configuration                                                                       | [ConfigResponse](#schemaconfigresponse)     |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1) | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)  | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)   | Not found                                                                                  | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
album_id & share_id, cookie_jwt
</aside>

## Export the full server configuration as JSON.

<a id="opIdexport_config_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/config/export \
  -H 'Accept: application/json'

```

```http
GET /get/config/export HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/config/export',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/config/export',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/config/export', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/config/export', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/config/export");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/config/export", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/config/export`

Returns the complete serialized configuration with the signing key redacted
(`authKey` is removed, never exported), so the document stays safe to store
alongside backups. `webRoot` is the only other field never serialized.

Errors: 400 invalid input — 401 no valid admin credentials.

> Example responses

> 200 Response

```json
{
  "address": "string",
  "allowRegistration": true,
  "authKey": "string",
  "autoRenameUploads": true,
  "bootstrapAdmin": true,
  "dataHome": "string",
  "fsNotifyWatcher": true,
  "imagePath": "string",
  "indexBackstopIntervalSecs": 0,
  "loginIpBaseBanSecs": 0,
  "loginIpLongBaseBanSecs": 0,
  "loginIpLongMaxBanSecs": 0,
  "loginIpLongMaxFailures": 0,
  "loginIpLongWindowSecs": 0,
  "loginIpMaxBanSecs": 0,
  "loginIpMaxFailures": 0,
  "loginIpWindowSecs": 0,
  "loginUserLongBaseBanSecs": 0,
  "loginUserLongMaxBanSecs": 0,
  "loginUserLongMaxFailures": 0,
  "loginUserLongWindowSecs": 0,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "port": 0,
  "readOnlyMode": true,
  "trivialPasswords": true,
  "trustProxyForwardedFor": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "usersHome": "string",
  "validateUploadContent": true
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="export-the-full-server-configuration-as-json.-responses">Responses</h3>

| Status | Meaning                                                          | Description                                                                                | Schema                                      |
| ------ | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)          | Exported configuration                                                                     | [AppConfig](#schemaappconfig)               |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1) | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)  | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Complete a filesystem directory path for the path-completion field.

<a id="opIdget_fs_completion"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/path-completion \
  -H 'Accept: application/json'

```

```http
GET /get/path-completion HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/path-completion',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/path-completion',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/path-completion', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/path-completion', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/path-completion");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/path-completion", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/path-completion`

An absent or blank `path` returns the platform roots plus the subdirectories
of the server's working directory with `is_default: true`. A trailing
separator lists that directory, a bare name is matched against the roots and
the working directory, and a path with a parent lists the parent filtered by
its last segment.

Corner cases: only directories are returned, as absolute paths, sorted
case-insensitively and truncated to 50 entries. A non-empty prefix that
matches nothing is a 404, while a prefix-less listing that finds nothing
answers 200 with no children.

Errors: 400 invalid input — 401 no valid admin credentials — 404 the prefix
matched no directory — 500 the directory could not be read.

<h3 id="complete-a-filesystem-directory-path-for-the-path-completion-field.-parameters">Parameters</h3>

| Name | In    | Type   | Required | Description                                                                              |
| ---- | ----- | ------ | -------- | ---------------------------------------------------------------------------------------- |
| path | query | string | false    | Directory path prefix to complete; absent or blank lists the roots and working directory |

> Example responses

> 200 Response

```json
{
  "children": [
    "string"
  ],
  "is_default": true,
  "roots": [
    "string"
  ]
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="complete-a-filesystem-directory-path-for-the-path-completion-field.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Filesystem path completion                                                                 | [FsCompletion](#schemafscompletion)         |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Lift the read-only kill-switch.

<a id="opIddisable_read_only_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/admin/config/disable-read-only \
  -H 'Accept: application/json'

```

```http
POST /post/admin/config/disable-read-only HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/post/admin/config/disable-read-only',
{
  method: 'POST',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.post '/post/admin/config/disable-read-only',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.post('/post/admin/config/disable-read-only', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/admin/config/disable-read-only', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/admin/config/disable-read-only");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/admin/config/disable-read-only", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/admin/config/disable-read-only`

Clears `readOnlyMode` and persists the change. Admin-only and deliberately NOT
gated by `GuardMutate`: lifting the kill-switch must be callable while it is
on. Requires re-authentication via the `X-Picasu-Password` header (403 when it
is missing or wrong).

Errors: 401 missing or invalid admin credentials — 403 missing or wrong
re-authentication password — 500 config write failure.

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="lift-the-read-only-kill-switch.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Read-only mode disabled                                                                    | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Rotate the JWT signing key.

<a id="opIdreset_auth_key_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/config/auth-key/reset \
  -H 'Accept: application/json'

```

```http
POST /post/config/auth-key/reset HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/post/config/auth-key/reset',
{
  method: 'POST',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.post '/post/config/auth-key/reset',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.post('/post/config/auth-key/reset', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/config/auth-key/reset', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/config/auth-key/reset");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/config/auth-key/reset", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/config/auth-key/reset`

Generates a new strong random key, persists it to the owner-only secrets file,
and installs it in memory. All previously issued tokens stop verifying, so
every session is invalidated by construction. Overrides from `PICASU_AUTH_KEY`
still win at the next boot (they are never persisted).

Errors: 401 missing or invalid admin credentials — 405 read-only mode — 500
the new key could not be stored.

> Example responses

> 200 Response

```json
{
  "hasAuthKey": true
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="rotate-the-jwt-signing-key.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                              |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | --------------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Signing key rotated                                                                        | [AuthKeyResetResponse](#schemaauthkeyresetresponse) |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody)         |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                                |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                                |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Patch the runtime-tier configuration.

<a id="opIdupdate_admin_config_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X PUT /put/admin/config \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
PUT /put/admin/config HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "address": "string",
  "allowRegistration": true,
  "authKey": "string",
  "autoRenameUploads": true,
  "bootstrapAdmin": true,
  "fsNotifyWatcher": true,
  "loginIpBaseBanSecs": 0,
  "loginIpLongBaseBanSecs": 0,
  "loginIpLongMaxBanSecs": 0,
  "loginIpLongMaxFailures": 0,
  "loginIpLongWindowSecs": 0,
  "loginIpMaxBanSecs": 0,
  "loginIpMaxFailures": 0,
  "loginIpWindowSecs": 0,
  "loginUserLongBaseBanSecs": 0,
  "loginUserLongMaxBanSecs": 0,
  "loginUserLongMaxFailures": 0,
  "loginUserLongWindowSecs": 0,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "port": 0,
  "readOnlyMode": true,
  "trivialPasswords": true,
  "trustProxyForwardedFor": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "validateUploadContent": true
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/put/admin/config',
{
  method: 'PUT',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.put '/put/admin/config',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.put('/put/admin/config', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('PUT','/put/admin/config', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/put/admin/config");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("PUT");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("PUT", "/put/admin/config", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`PUT /put/admin/config`

Applies the posted runtime fields, rewrites `config.toml` and returns the
applied subset. Host-only and managed knobs in the body are rejected.
Admin-only and read-only-gated.

Errors: 400 host-only or managed knob present, or `uploadFolder` is absolute
or contains `..` — 401 missing or invalid admin credentials — 405 read-only
mode — 500 config write failure.

> Body parameter

```json
{
  "address": "string",
  "allowRegistration": true,
  "authKey": "string",
  "autoRenameUploads": true,
  "bootstrapAdmin": true,
  "fsNotifyWatcher": true,
  "loginIpBaseBanSecs": 0,
  "loginIpLongBaseBanSecs": 0,
  "loginIpLongMaxBanSecs": 0,
  "loginIpLongMaxFailures": 0,
  "loginIpLongWindowSecs": 0,
  "loginIpMaxBanSecs": 0,
  "loginIpMaxFailures": 0,
  "loginIpWindowSecs": 0,
  "loginUserLongBaseBanSecs": 0,
  "loginUserLongMaxBanSecs": 0,
  "loginUserLongMaxFailures": 0,
  "loginUserLongWindowSecs": 0,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "port": 0,
  "readOnlyMode": true,
  "trivialPasswords": true,
  "trustProxyForwardedFor": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "validateUploadContent": true
}
```

<h3 id="patch-the-runtime-tier-configuration.-parameters">Parameters</h3>

| Name | In   | Type                                                            | Required | Description |
| ---- | ---- | --------------------------------------------------------------- | -------- | ----------- |
| body | body | [PartialUpdateConfigRequest](#schemapartialupdateconfigrequest) | true     | none        |

> Example responses

> 200 Response

```json
{
  "config": {
    "allowRegistration": true,
    "autoRenameUploads": true,
    "fsNotifyWatcher": true,
    "maxUploadSize": 0,
    "normalizeUploadFilenames": true,
    "readOnlyMode": true,
    "uploadFolder": "string",
    "useClientTimestampInfo": true,
    "validateUploadContent": true
  },
  "restartRequired": [
    "string"
  ]
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="patch-the-runtime-tier-configuration.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                                        |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Config updated                                                                             | [AdminConfigUpdateResponse](#schemaadminconfigupdateresponse) |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                                          |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody)                   |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                                          |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                                          |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                                          |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

<h1 id="picasu-index">index</h1>

Filesystem indexing jobs and full rebuild

## Report the state of the most recently started album-indexing job.

<a id="opIdget_album_index_status"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/index/status \
  -H 'Accept: application/json'

```

```http
GET /get/index/status HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/index/status',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/index/status',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/index/status', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/index/status', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/index/status");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/index/status", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/index/status`

The body carries the job's state (`idle`, `running`, `completed`, `canceled`
or `failed`), the root it walks, the `scanned` / `matched` / `processed` /
`failed` counters, `startedAt` / `finishedAt` epoch milliseconds and
`cancelRequested`, so an album-index run can be polled until it settles.

Corner cases: before the first run the state is `idle` with zeroed counters
and no timestamps. Only the album-index job writes this status: a new run
overwrites it, and single-image indexing never appears here.

Errors: 401 no valid admin credentials.

> Example responses

> 200 Response

```json
{
  "cancelRequested": true,
  "failed": 0,
  "failedPaths": [
    "string"
  ],
  "finishedAt": 0,
  "matched": 0,
  "processed": 0,
  "root": "string",
  "scanned": 0,
  "startedAt": 0,
  "state": "idle"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="report-the-state-of-the-most-recently-started-album-indexing-job.-responses">Responses</h3>

| Status | Meaning                                                         | Description                                                                                | Schema                                      |
| ------ | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)         | Album index status                                                                         | [AlbumIndexStatus](#schemaalbumindexstatus) |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Index every media file under a directory tree in the background.

<a id="opIdindex_album_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/index/album \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json'

```

```http
POST /post/index/album HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = '{
  "album": "string",
  "clear": true,
  "root": "string"
}';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json'
};

fetch('/post/index/album',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json'
}

result = RestClient.post '/post/index/album',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json'
}

r = requests.post('/post/index/album', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/index/album', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/index/album");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/index/album", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/index/album`

`album` is a directory path relative to `IMAGE_HOME`, where `"/"` selects the
root. The walk is asynchronous: the response returns once the job is accepted,
and progress — the scanned, matched, processed and failed counters plus the
final state — is reported by `GET /get/index/status`.

Corner cases: One album-index job runs at a time, so a request made while
another job is running is a 409. The walk does not stop at a file it cannot
read or decode; it counts the failure and carries on.

Errors: 400 no `imagePath` configured, a path that is missing or not a
directory, or a Picasu internal data directory — 401 missing or invalid
credentials — 405 read-only mode — 409 an index job is already running.

> Body parameter

```json
{
  "album": "string",
  "clear": true,
  "root": "string"
}
```

<h3 id="index-every-media-file-under-a-directory-tree-in-the-background.-parameters">Parameters</h3>

| Name | In   | Type                                          | Required | Description |
| ---- | ---- | --------------------------------------------- | -------- | ----------- |
| body | body | [IndexAlbumRequest](#schemaindexalbumrequest) | true     | none        |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="index-every-media-file-under-a-directory-tree-in-the-background.-responses">Responses</h3>

| Status | Meaning                                                                  | Description                                                                                | Schema                                      |
| ------ | ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 202    | [Accepted](https://tools.ietf.org/html/rfc7231#section-6.3.3)            | Album indexing started                                                                     | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)         | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)          | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)  | Read-only mode                                                                             | None                                        |
| 409    | [Conflict](https://tools.ietf.org/html/rfc7231#section-6.5.8)            | An index job is already running                                                            | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity                                                                       | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Request cancellation of the running album index job.

<a id="opIdcancel_album_index_handler"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/index/cancel \
  -H 'Accept: application/json'

```

```http
POST /post/index/cancel HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/post/index/cancel',
{
  method: 'POST',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.post '/post/index/cancel',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.post('/post/index/cancel', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/index/cancel', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/index/cancel");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/index/cancel", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/index/cancel`

Stores a cancel flag that the running walk checks as it goes; the response
returns as soon as the flag is set, while the job itself keeps walking until
it reaches its next directory entry.

Corner cases: Cancellation is cooperative, not immediate. While the walk winds
down the job reports `cancelRequested` with its state still `running`; the
state settles as `canceled` only once the walk has actually stopped.

Errors: 400 malformed request — 401 missing or invalid credentials — 404 no
index job is active.

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="request-cancellation-of-the-running-album-index-job.-responses">Responses</h3>

| Status | Meaning                                                          | Description                                                                                | Schema                                      |
| ------ | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)          | Album index cancelled                                                                      | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1) | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)  | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)   | No active index job                                                                        | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

<h1 id="picasu-serving">serving</h1>

Media byte delivery (compressed and original files)

## Serve the compressed thumbnail or preview of a hashed asset.

<a id="opIdcompressed_file"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /object/compressed/{file_path} \
  -H 'Accept: application/json' \
  -H 'x-album-id: API_KEY' \
  -H 'x-share-id: API_KEY'

```

```http
GET /object/compressed/{file_path} HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json',
  'x-album-id':'API_KEY',
  'x-share-id':'API_KEY'
};

fetch('/object/compressed/{file_path}',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json',
  'x-album-id' => 'API_KEY',
  'x-share-id' => 'API_KEY'
}

result = RestClient.get '/object/compressed/{file_path}',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json',
  'x-album-id': 'API_KEY',
  'x-share-id': 'API_KEY'
}

r = requests.get('/object/compressed/{file_path}', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
    'x-album-id' => 'API_KEY',
    'x-share-id' => 'API_KEY',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/object/compressed/{file_path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/object/compressed/{file_path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
        "x-album-id": []string{"API_KEY"},
        "x-share-id": []string{"API_KEY"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/object/compressed/{file_path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /object/compressed/{file_path}`

Resolves the requested path under `DATA_HOME/object/compressed` and serves
`.jpg` in a single response or `.mp4` as a range-capable stream pinned to
`video/mp4`.

Corner cases: one image-serving token authorizes exactly one file — its `hash`
claim must equal the id in the last path segment. Any extension other than
`.jpg` or `.mp4`, and a path without an extension, are rejected as invalid
input.

Errors: 400 unsupported or missing file extension — 401 no valid admin or
share credentials, or no image-serving token for this file — 500 the
compressed file could not be opened.

<h3 id="serve-the-compressed-thumbnail-or-preview-of-a-hashed-asset.-parameters">Parameters</h3>

| Name      | In   | Type   | Required | Description                                                                            |
| --------- | ---- | ------ | -------- | -------------------------------------------------------------------------------------- |
| file_path | path | string | true     | Path of the file below DATA_HOME/object/compressed; the extension must be .jpg or .mp4 |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="serve-the-compressed-thumbnail-or-preview-of-a-hashed-asset.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Compressed file                                                                            | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
album_id & share_id, cookie_jwt, bearer_token
</aside>

## Serve the original file from its current location under `imagePath`.

<a id="opIdimported_file"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /object/imported/{file_path} \
  -H 'Accept: application/json' \
  -H 'x-album-id: API_KEY' \
  -H 'x-share-id: API_KEY'

```

```http
GET /object/imported/{file_path} HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json',
  'x-album-id':'API_KEY',
  'x-share-id':'API_KEY'
};

fetch('/object/imported/{file_path}',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json',
  'x-album-id' => 'API_KEY',
  'x-share-id' => 'API_KEY'
}

result = RestClient.get '/object/imported/{file_path}',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json',
  'x-album-id': 'API_KEY',
  'x-share-id': 'API_KEY'
}

r = requests.get('/object/imported/{file_path}', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
    'x-album-id' => 'API_KEY',
    'x-share-id' => 'API_KEY',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/object/imported/{file_path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/object/imported/{file_path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
        "x-album-id": []string{"API_KEY"},
        "x-share-id": []string{"API_KEY"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/object/imported/{file_path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /object/imported/{file_path}`

There is no copy under `DATA_HOME`: `imagePath` holds the single authoritative
copy. The last path segment is `<id>.<ext>`, where `id` is the asset ID, and
the record for that ID names the location the file is streamed from.

Corner cases: resolving is by asset ID alone — there is no hash fallback — and
the image-serving token must both grant original access and name this asset in
its `asset_id` claim.

Errors: 400 the path carries no usable asset id — 401 no valid admin or share
credentials, or no image-serving token granting original access — 404 unknown
asset id — 500 the asset record or the file could not be read.

<h3 id="serve-the-original-file-from-its-current-location-under-`imagepath`.-parameters">Parameters</h3>

| Name      | In   | Type   | Required | Description                                                          |
| --------- | ---- | ------ | -------- | -------------------------------------------------------------------- |
| file_path | path | string | true     | Path of the original below imagePath; the last segment is <id>.<ext> |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="serve-the-original-file-from-its-current-location-under-`imagepath`.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Imported original file                                                                     | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
album_id & share_id, cookie_jwt, bearer_token
</aside>

## Serve the viewer preview of a hashed asset.

<a id="opIdpreview_file"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /object/preview/{file_path} \
  -H 'Accept: application/json' \
  -H 'x-album-id: API_KEY' \
  -H 'x-share-id: API_KEY'

```

```http
GET /object/preview/{file_path} HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json',
  'x-album-id':'API_KEY',
  'x-share-id':'API_KEY'
};

fetch('/object/preview/{file_path}',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json',
  'x-album-id' => 'API_KEY',
  'x-share-id' => 'API_KEY'
}

result = RestClient.get '/object/preview/{file_path}',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json',
  'x-album-id': 'API_KEY',
  'x-share-id': 'API_KEY'
}

r = requests.get('/object/preview/{file_path}', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
    'x-album-id' => 'API_KEY',
    'x-share-id' => 'API_KEY',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/object/preview/{file_path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/object/preview/{file_path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
        "x-album-id": []string{"API_KEY"},
        "x-share-id": []string{"API_KEY"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/object/preview/{file_path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /object/preview/{file_path}`

Resolves the requested path under `DATA_HOME/object/preview` and serves the
`.jpg` file in a single response.

Corner cases: one image-serving token authorizes exactly one file — its `hash`
claim must equal the id in the last path segment. Any extension other than
`.jpg`, and a path without an extension, are rejected as invalid input.

Errors: 400 unsupported or missing file extension — 401 no valid admin or
share credentials, or no image-serving token for this file — 500 the preview
could not be opened.

<h3 id="serve-the-viewer-preview-of-a-hashed-asset.-parameters">Parameters</h3>

| Name      | In   | Type   | Required | Description                                                                 |
| --------- | ---- | ------ | -------- | --------------------------------------------------------------------------- |
| file_path | path | string | true     | Path of the file below DATA_HOME/object/preview; the extension must be .jpg |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="serve-the-viewer-preview-of-a-hashed-asset.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Viewer preview                                                                             | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
album_id & share_id, cookie_jwt, bearer_token
</aside>

## Serve the grid thumbnail of a hashed asset.

<a id="opIdthumb_file"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /object/thumb/{file_path} \
  -H 'Accept: application/json' \
  -H 'x-album-id: API_KEY' \
  -H 'x-share-id: API_KEY'

```

```http
GET /object/thumb/{file_path} HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json',
  'x-album-id':'API_KEY',
  'x-share-id':'API_KEY'
};

fetch('/object/thumb/{file_path}',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json',
  'x-album-id' => 'API_KEY',
  'x-share-id' => 'API_KEY'
}

result = RestClient.get '/object/thumb/{file_path}',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json',
  'x-album-id': 'API_KEY',
  'x-share-id': 'API_KEY'
}

r = requests.get('/object/thumb/{file_path}', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
    'x-album-id' => 'API_KEY',
    'x-share-id' => 'API_KEY',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/object/thumb/{file_path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/object/thumb/{file_path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
        "x-album-id": []string{"API_KEY"},
        "x-share-id": []string{"API_KEY"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/object/thumb/{file_path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /object/thumb/{file_path}`

Resolves the requested path under `DATA_HOME/object/thumb` and serves the
`.jpg` file in a single response.

Corner cases: one image-serving token authorizes exactly one file — its `hash`
claim must equal the id in the last path segment. Any extension other than
`.jpg`, and a path without an extension, are rejected as invalid input.

Errors: 400 unsupported or missing file extension — 401 no valid admin or
share credentials, or no image-serving token for this file — 500 the thumbnail
could not be opened.

<h3 id="serve-the-grid-thumbnail-of-a-hashed-asset.-parameters">Parameters</h3>

| Name      | In   | Type   | Required | Description                                                               |
| --------- | ---- | ------ | -------- | ------------------------------------------------------------------------- |
| file_path | path | string | true     | Path of the file below DATA_HOME/object/thumb; the extension must be .jpg |

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="serve-the-grid-thumbnail-of-a-hashed-asset.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Grid thumbnail                                                                             | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
album_id & share_id, cookie_jwt, bearer_token
</aside>

<h1 id="picasu-timeline">timeline</h1>

Grid/list data: prefetch, rows, scrollbar, tag list, export

## Serve one page of timeline/list rows for a snapshot timestamp.

<a id="opIdget_data"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/get-data?timestamp=0&start=0&end=0 \
  -H 'Accept: application/json' \
  -H 'Authorization: Bearer {access-token}'

```

```http
GET /get/get-data?timestamp=0&start=0&end=0 HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json',
  'Authorization':'Bearer {access-token}'
};

fetch('/get/get-data?timestamp=0&start=0&end=0',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json',
  'Authorization' => 'Bearer {access-token}'
}

result = RestClient.get '/get/get-data',
  params: {
  'timestamp' => 'integer(int64)',
'start' => 'integer',
'end' => 'integer'
}, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json',
  'Authorization': 'Bearer {access-token}'
}

r = requests.get('/get/get-data', params={
  'timestamp': '0',  'start': '0',  'end': '0'
}, headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
    'Authorization' => 'Bearer {access-token}',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/get-data', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/get-data?timestamp=0&start=0&end=0");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
        "Authorization": []string{"Bearer {access-token}"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/get-data", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/get-data`

Returns the rows in the half-open index range `[start, end)` of the snapshot
named by `timestamp`. Media rows carry identity and timing fields only, so
tags, EXIF, description and rating come from the single-asset metadata
operation; album rows additionally carry their stored title, cover and counts,
which their tiles render.

Corner cases: `end` is clamped to the snapshot length, and a range that starts
past it answers with an empty array rather than an error. Each row's timestamp
is the snapshot's own sort date, so a media row keeps its EXIF-derived date.

Errors: 400 unknown or expired snapshot id — 401 missing, invalid, or
mismatched prefetch token — 500 the snapshot or an asset record could not be
read.

<h3 id="serve-one-page-of-timeline/list-rows-for-a-snapshot-timestamp.-parameters">Parameters</h3>

| Name      | In    | Type           | Required | Description                                                        |
| --------- | ----- | -------------- | -------- | ------------------------------------------------------------------ |
| timestamp | query | integer(int64) | true     | Snapshot to read, identified by the timestamp returned by prefetch |
| start     | query | integer        | true     | First row index of the requested range (inclusive)                 |
| end       | query | integer        | true     | Row index to stop at (exclusive), clamped to the snapshot length   |

> Example responses

> 200 Response

```json
[
  {
    "abstractData": {},
    "assetId": "string",
    "coverHash": "string",
    "timestamp": 0,
    "token": "string"
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="serve-one-page-of-timeline/list-rows-for-a-snapshot-timestamp.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Data by timestamp range                                                                    | Inline                                      |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="serve-one-page-of-timeline/list-rows-for-a-snapshot-timestamp.-responseschema">Response Schema</h3>

Status Code **200**

| Name           | Type                                                        | Required | Restrictions | Description                                                                                                                                                               |
| -------------- | ----------------------------------------------------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| *anonymous*    | [[DataBaseTimestampReturn](#schemadatabasetimestampreturn)] | false    | none         | none                                                                                                                                                                      |
| » abstractData | object                                                      | true     | none         | none                                                                                                                                                                      |
| » assetId      | string                                                      | true     | none         | Path-primary asset ID.                                                                                                                                                    |
| » coverHash    | string,null                                                 | false    | none         | For albums: the cover image's content hash (used for compressed<br>thumbnail URL construction and token validation). `None` for media<br>items or albums without a cover. |
| » timestamp    | integer(int64)                                              | true     | none         | none                                                                                                                                                                      |
| » token        | string                                                      | true     | none         | none                                                                                                                                                                      |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
bearer_token
</aside>

## Export the whole tree as JSON.

<a id="opIdget_export"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/get-export \
  -H 'Accept: application/json'

```

```http
GET /get/get-export HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/get-export',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/get-export',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/get-export', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/get-export', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/get-export");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/get-export", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/get-export`

Applies no album, share or trash filtering. Streams a JSON array of
`{key, value}` entries — one per stored metadata row composed with its
identity record — served as `application/octet-stream`.

Corner cases: the response starts before iteration, so rows whose identity
record is missing or unparsable are skipped silently and the array may be
incomplete; a failure to start iterating answers with an `{"error":…}` body
instead of the array.

Errors: 400 invalid input — 401 no valid admin credentials — 500 the tables
could not be opened.

> Example responses

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="export-the-whole-tree-as-json.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Export data as JSON                                                                        | None                                        |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Serve the display layout of one batched row of a snapshot.

<a id="opIdget_rows"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/get-rows?index=0&timestamp=0 \
  -H 'Accept: application/json' \
  -H 'Authorization: Bearer {access-token}'

```

```http
GET /get/get-rows?index=0&timestamp=0 HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json',
  'Authorization':'Bearer {access-token}'
};

fetch('/get/get-rows?index=0&timestamp=0',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json',
  'Authorization' => 'Bearer {access-token}'
}

result = RestClient.get '/get/get-rows',
  params: {
  'index' => 'integer',
'timestamp' => 'integer(int64)'
}, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json',
  'Authorization': 'Bearer {access-token}'
}

r = requests.get('/get/get-rows', params={
  'index': '0',  'timestamp': '0'
}, headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
    'Authorization' => 'Bearer {access-token}',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/get-rows', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/get-rows?index=0&timestamp=0");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
        "Authorization": []string{"Bearer {access-token}"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/get-rows", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/get-rows`

`index` addresses a batch of 20 consecutive snapshot entries. The response
reports the batch's `start` / `end` offsets plus each entry's display width
and height and nothing else — no asset data — so a virtualized grid can
reserve space before it fetches the rows themselves.

Corner cases: an `index` beyond the snapshot's last batch is a server-side
fault rather than an empty row, and the last batch of a snapshot shorter than
20 entries is reported with `end` past the snapshot length.

Errors: 400 unknown or expired snapshot id — 401 missing, invalid, or
mismatched prefetch token — 500 the snapshot could not be read or the row
index is out of bounds.

<h3 id="serve-the-display-layout-of-one-batched-row-of-a-snapshot.-parameters">Parameters</h3>

| Name      | In    | Type           | Required | Description                                                        |
| --------- | ----- | -------------- | -------- | ------------------------------------------------------------------ |
| index     | query | integer        | true     | Batch to lay out, addressing 20 consecutive snapshot entries       |
| timestamp | query | integer(int64) | true     | Snapshot to read, identified by the timestamp returned by prefetch |

> Example responses

> 200 Response

```json
{
  "displayElements": [
    {
      "displayHeight": 0,
      "displayWidth": 0
    }
  ],
  "end": 0,
  "rowIndex": 0,
  "start": 0
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="serve-the-display-layout-of-one-batched-row-of-a-snapshot.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Row data                                                                                   | [Row](#schemarow)                           |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
bearer_token
</aside>

## Serve the scroll bar positions of a snapshot.

<a id="opIdget_scroll_bar"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/get-scroll-bar?timestamp=0 \
  -H 'Accept: application/json' \
  -H 'Authorization: Bearer {access-token}'

```

```http
GET /get/get-scroll-bar?timestamp=0 HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json',
  'Authorization':'Bearer {access-token}'
};

fetch('/get/get-scroll-bar?timestamp=0',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json',
  'Authorization' => 'Bearer {access-token}'
}

result = RestClient.get '/get/get-scroll-bar',
  params: {
  'timestamp' => 'integer(int64)'
}, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json',
  'Authorization': 'Bearer {access-token}'
}

r = requests.get('/get/get-scroll-bar', params={
  'timestamp': '0'
}, headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
    'Authorization' => 'Bearer {access-token}',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/get-scroll-bar', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/get-scroll-bar?timestamp=0");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
        "Authorization": []string{"Bearer {access-token}"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/get-scroll-bar", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/get-scroll-bar`

Returns one entry per year/month boundary in snapshot order, each naming the
`index` of the first entry in that bucket, so scroll bar positions map onto
dates without loading any rows.

Errors: 400 unknown or expired snapshot id — 401 missing, invalid, or
mismatched prefetch token.

<h3 id="serve-the-scroll-bar-positions-of-a-snapshot.-parameters">Parameters</h3>

| Name      | In    | Type           | Required | Description                                                        |
| --------- | ----- | -------------- | -------- | ------------------------------------------------------------------ |
| timestamp | query | integer(int64) | true     | Snapshot to read, identified by the timestamp returned by prefetch |

> Example responses

> 200 Response

```json
[
  {
    "index": 0,
    "month": 0,
    "year": 0
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="serve-the-scroll-bar-positions-of-a-snapshot.-responses">Responses</h3>

| Status | Meaning                                                          | Description                                                                                | Schema                                      |
| ------ | ---------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)          | Scroll bar data                                                                            | Inline                                      |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1) | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)  | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)   | Not found                                                                                  | None                                        |

<h3 id="serve-the-scroll-bar-positions-of-a-snapshot.-responseschema">Response Schema</h3>

Status Code **200**

| Name        | Type                                    | Required | Restrictions | Description |
| ----------- | --------------------------------------- | -------- | ------------ | ----------- |
| *anonymous* | [[ScrollBarData](#schemascrollbardata)] | false    | none         | none        |
| » index     | integer                                 | true     | none         | none        |
| » month     | integer                                 | true     | none         | none        |
| » year      | integer                                 | true     | none         | none        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
bearer_token
</aside>

## List every tag in the tree with the number of assets carrying it.

<a id="opIdget_tags"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /get/get-tags \
  -H 'Accept: application/json'

```

```http
GET /get/get-tags HTTP/1.1

Accept: application/json

```

```javascript

const headers = {
  'Accept':'application/json'
};

fetch('/get/get-tags',
{
  method: 'GET',

  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Accept' => 'application/json'
}

result = RestClient.get '/get/get-tags',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Accept': 'application/json'
}

r = requests.get('/get/get-tags', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/get/get-tags', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/get-tags");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/get/get-tags", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /get/get-tags`

Counts every stored tag in the tree together with how many assets carry it, so
the result covers assets outside the snapshot or share a client happens to be
viewing.

Corner cases: the counts are accumulated in parallel, so the order of the
returned list is unspecified and not stable between calls.

Errors: 400 invalid input — 401 missing, invalid or share-role session — 403
no enrolled users — 500 storage failure.

> Example responses

> 200 Response

```json
[
  {
    "number": 0,
    "tag": "string"
  }
]
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="list-every-tag-in-the-tree-with-the-number-of-assets-carrying-it.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | List of tags                                                                               | Inline                                      |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="list-every-tag-in-the-tree-with-the-number-of-assets-carrying-it.-responseschema">Response Schema</h3>

Status Code **200**

| Name        | Type                        | Required | Restrictions | Description |
| ----------- | --------------------------- | -------- | ------------ | ----------- |
| *anonymous* | [[TagInfo](#schemataginfo)] | false    | none         | none        |
| » number    | integer                     | true     | none         | none        |
| » tag       | string                      | true     | none         | none        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

## Evaluate a list query, snapshot its result, and return the snapshot id.

<a id="opIdprefetch"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /get/prefetch \
  -H 'Content-Type: application/json' \
  -H 'Accept: application/json' \
  -H 'x-album-id: API_KEY' \
  -H 'x-share-id: API_KEY'

```

```http
POST /get/prefetch HTTP/1.1

Content-Type: application/json
Accept: application/json

```

```javascript
const inputBody = 'null';
const headers = {
  'Content-Type':'application/json',
  'Accept':'application/json',
  'x-album-id':'API_KEY',
  'x-share-id':'API_KEY'
};

fetch('/get/prefetch',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'application/json',
  'Accept' => 'application/json',
  'x-album-id' => 'API_KEY',
  'x-share-id' => 'API_KEY'
}

result = RestClient.post '/get/prefetch',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'application/json',
  'Accept': 'application/json',
  'x-album-id': 'API_KEY',
  'x-share-id': 'API_KEY'
}

r = requests.post('/get/prefetch', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'application/json',
    'Accept' => 'application/json',
    'x-album-id' => 'API_KEY',
    'x-share-id' => 'API_KEY',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/get/prefetch', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/get/prefetch");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"application/json"},
        "Accept": []string{"application/json"},
        "x-album-id": []string{"API_KEY"},
        "x-share-id": []string{"API_KEY"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/get/prefetch", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /get/prefetch`

The optional JSON filter body selects the assets to include; results are
cached by expression, `locate` and tree version, so an identical query reuses
the snapshot that already exists. The response carries the snapshot
`timestamp`, the row count, the `locateTo` index, a new prefetch bearer token
valid for 300 seconds, and the resolved share when the query ran for one. That
token and timestamp are what the row, data and scroll bar operations require.

Corner cases: the filter body is optional, and a body the server cannot parse
is treated as absent and selects the whole tree. For a share the album filter
is combined with the supplied expression, and a share that hides metadata
additionally rewrites the filter so metadata-derived conditions (tag, path,
camera make or model) can never match. `locate` names the asset whose row
index comes back as `locateTo`, which is `null` when that asset is not in the
result. `sharer` scopes the result to albums granted by that sharer (the My
Albums drill-in); a share-role caller cannot use it.

Errors: 400 half-supplied share credentials or an id that is not an album —
401 no valid admin or share credentials — 500 the tree could not be read or
the snapshot could not be stored.

> Body parameter

```json
null
```

<h3 id="evaluate-a-list-query,-snapshot-its-result,-and-return-the-snapshot-id.-parameters">Parameters</h3>

| Name             | In    | Type    | Required | Description                                                           |
| ---------------- | ----- | ------- | -------- | --------------------------------------------------------------------- |
| locate           | query | string  | false    | Asset whose row index comes back as locateTo                          |
| include_personal | query | boolean | false    | Opt-in flag including the caller's own personal items in the timeline |
| sharer           | query | string  | false    | Sharer whose granted albums this query drills into                    |
| body             | body  | any     | true     | none                                                                  |

> Example responses

> 200 Response

```json
{
  "prefetch": {
    "dataLength": 0,
    "locateTo": 0,
    "timestamp": 0
  },
  "resolvedShareOpt": {
    "albumId": "string",
    "albumTitle": "string",
    "share": {
      "createdBy": "string",
      "description": "string",
      "exp": 0,
      "password": "string",
      "showDownload": true,
      "showMetadata": true,
      "showUpload": true,
      "url": "string"
    }
  },
  "token": "string"
}
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="evaluate-a-list-query,-snapshot-its-result,-and-return-the-snapshot-id.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Prefetch result                                                                            | [PrefetchReturn](#schemaprefetchreturn)     |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                                                                  | None                                        |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3)   | Unprocessable entity                                                                       | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
album_id & share_id, cookie_jwt
</aside>

<h1 id="picasu-upload">upload</h1>

File upload

## Upload a single media file into an album or the upload folder and store it.

<a id="opIdupload"></a>

> Code samples

```shell
# You can also use wget
curl -X POST /post/upload \
  -H 'Content-Type: multipart/form-data' \
  -H 'Accept: application/json'

```

```http
POST /post/upload HTTP/1.1

Content-Type: multipart/form-data
Accept: application/json

```

```javascript
const inputBody = '{}';
const headers = {
  'Content-Type':'multipart/form-data',
  'Accept':'application/json'
};

fetch('/post/upload',
{
  method: 'POST',
  body: inputBody,
  headers: headers
})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

headers = {
  'Content-Type' => 'multipart/form-data',
  'Accept' => 'application/json'
}

result = RestClient.post '/post/upload',
  params: {
  }, headers: headers

p JSON.parse(result)

```

```python
import requests
headers = {
  'Content-Type': 'multipart/form-data',
  'Accept': 'application/json'
}

r = requests.post('/post/upload', headers = headers)

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$headers = array(
    'Content-Type' => 'multipart/form-data',
    'Accept' => 'application/json',
);

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('POST','/post/upload', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/post/upload");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("POST");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    headers := map[string][]string{
        "Content-Type": []string{"multipart/form-data"},
        "Accept": []string{"application/json"},
    }

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("POST", "/post/upload", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`POST /post/upload`

With a target album the file lands in that album's own directory; without one
it lands in the configured `uploadFolder` below `imagePath`, which becomes its
own top-level album. The file is written to its final location and a 200
response returns the stored name plus the target directory
(`{"files": [...], "dir": ...}`) so the client can poll for exactly what
landed; indexing happens asynchronously in the background, so a row may not be
visible immediately.

Corner cases: Credentials may be admin or share — a share is accepted when it
sets `showUpload`, is unexpired, matches `x-share-password` and names the same
album as `presigned_album_id_opt`. `on_conflict` defaults to `rename`, which
suffixes a collision `-001`, `-002`, …; `skip` discards the file without
writing or indexing it, and any other value is a 400. The single uploaded file
is validated before it is written, so a rejected name, an extension outside
the image or video whitelist, or unidentifiable bytes abort the request with a
400 and leave nothing behind. The stored extension always comes from the
part's `Content-Type` rather than the client filename. Content that passes the
cheap pre-flight checks but is later rejected by the full decode pipeline is
not removed and does not fail the request: it is reported as a failed scan
later. Each request stands alone: any file that is stored is a success, and a
failure applies only to that request.

Errors: 400 unknown `on_conflict`, unsupported or mismatched file type,
rejected filename, missing `imagePath` — 401 missing or invalid session — 405
read-only mode — 500 storage failure.

> Body parameter

```yaml
{}

```

<h3 id="upload-a-single-media-file-into-an-album-or-the-upload-folder-and-store-it.-parameters">Parameters</h3>

| Name                   | In    | Type    | Required | Description                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ---------------------- | ----- | ------- | -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| presigned_album_id_opt | query | string  | false    | Target album id (at most 64 bytes); without it files land in the configured upload folder                                                                                                                                                                                                                                                                                                                                    |
| on_conflict            | query | string  | false    | Conflict policy for an existing target file: rename (default; suffixes -001, -002, …) or skip; any other value is a 400                                                                                                                                                                                                                                                                                                      |
| auto_rename            | query | boolean | false    | When true, uploaded filenames are sanitized automatically: forbidden characters are stripped, reserved Windows names are prefixed, and Unicode NFC normalization is applied; a name that degrades to empty falls back to 'upload', yielding an 'upload-{uuid}.{ext}' final name. When false, any file whose name cannot be kept as-is is rejected with a 400 error. Defaults to the server auto_rename_uploads setting (on). |
| body                   | body  | object  | true     | none                                                                                                                                                                                                                                                                                                                                                                                                                         |

> Example responses

> 200 Response

```json
null
```

> 401 Response

```json
{
  "context": [],
  "kind": "Auth",
  "message": "Unauthorized"
}
```

<h3 id="upload-a-single-media-file-into-an-album-or-the-upload-folder-and-store-it.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                                                                | Schema                                      |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ | ------------------------------------------- |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Upload successful                                                                          | Inline                                      |
| 400    | [Bad Request](https://tools.ietf.org/html/rfc7231#section-6.5.1)           | Invalid input                                                                              | None                                        |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1)            | Authentication credentials are missing, malformed, expired, or invalid for this operation. | [UnauthorizedBody](#schemaunauthorizedbody) |
| 403    | [Forbidden](https://tools.ietf.org/html/rfc7231#section-6.5.3)             | Forbidden                                                                                  | None                                        |
| 405    | [Method Not Allowed](https://tools.ietf.org/html/rfc7231#section-6.5.5)    | Read-only mode                                                                             | None                                        |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                                                             | None                                        |

<h3 id="upload-a-single-media-file-into-an-album-or-the-upload-folder-and-store-it.-responseschema">Response Schema</h3>

<aside class="warning">
To perform this operation, you must be authenticated by means of one of the following methods:
cookie_jwt
</aside>

<h1 id="picasu-pages">pages</h1>

SPA HTML page routes served from `router/get/get_page.rs`

## Serve the SPA shell; the client router opens the timeline.

<a id="opIdredirect_to_photo"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /

```

```http
GET / HTTP/1.1

```

```javascript

fetch('/',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /`

Returns `index.html` — the embedded asset in a build with `embed-frontend`,
otherwise `<web_root>/index.html` from the app config — the same shell every
page route returns. The Vue Router root record redirects `/` to `/timeline` in
the browser, so no server-side redirect is issued here.

<h3 id="serve-the-spa-shell;-the-client-router-opens-the-timeline.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the albums page.

<a id="opIdalbums"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /albums

```

```http
GET /albums HTTP/1.1

```

```javascript

fetch('/albums',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/albums',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/albums')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/albums', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/albums");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/albums", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /albums`

Returns the shared `index.html` shell for the `albums` client route. The album
list itself comes from the albums API route, which reads the album index, so
this route performs no lookup of its own.

Corner cases: An album URL has a different shape — `/album/<album-id>` — and
is matched by the rank-11 catch-all, which verifies that the album exists
before returning the same shell.

<h3 id="serve-the-spa-shell-for-the-albums-page.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for an albums view path resolved by the client.

<a id="opIdalbums_view"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /albums/view/{path}

```

```http
GET /albums/view/{path} HTTP/1.1

```

```javascript

fetch('/albums/view/{path}',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/albums/view/{path}',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/albums/view/{path}')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/albums/view/{path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/albums/view/{path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/albums/view/{path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /albums/view/{path}`

Returns `index.html` for `/albums/view/<path..>` at any depth. The captured
path is bound and discarded; the client router resolves the view
(`view/:assetId`) from the URL, so the server performs no lookup.

Corner cases: Every path below `/albums/view/` gets the shell, including one
the client router cannot resolve into an asset id.

<h3 id="serve-the-spa-shell-for-an-albums-view-path-resolved-by-the-client.-parameters">Parameters</h3>

| Name | In   | Type   | Required | Description                                                                           |
| ---- | ---- | ------ | -------- | ------------------------------------------------------------------------------------- |
| path | path | string | true     | View path below /albums/view/; served the SPA shell and resolved by the client router |

<h3 id="serve-the-spa-shell-for-an-albums-view-path-resolved-by-the-client.-responses">Responses</h3>

| Status | Meaning                                                                  | Description          | Schema |
| ------ | ------------------------------------------------------------------------ | -------------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | None   |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the configuration page.

<a id="opIdconfig"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /config

```

```http
GET /config HTTP/1.1

```

```javascript

fetch('/config',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/config',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/config')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/config', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/config");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/config", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /config`

Returns the shared `index.html` shell for the `config` client route. The
configuration the page shows is fetched separately from `/get/config`; this
route returns the shell and no configuration data.

<h3 id="serve-the-spa-shell-for-the-configuration-page.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the favicon.

<a id="opIdfavicon"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /favicon.ico

```

```http
GET /favicon.ico HTTP/1.1

```

```javascript

fetch('/favicon.ico',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/favicon.ico',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/favicon.ico')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/favicon.ico', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/favicon.ico");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/favicon.ico", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /favicon.ico`

Returns `favicon.ico` from the frontend build — the embedded asset in a build
with `embed-frontend`, otherwise `<web_root>/favicon.ico` — with the content
type guessed from the file extension.

Errors: 404 frontend build without the embedded asset — 500 open of
`<web_root>/favicon.ico` failed.

<h3 id="serve-the-favicon.-responses">Responses</h3>

| Status | Meaning                                                                    | Description    | Schema |
| ------ | -------------------------------------------------------------------------- | -------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Favicon file   | None   |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found      | None   |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell where the sign-in page is rendered.

<a id="opIdlogin"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /login

```

```http
GET /login HTTP/1.1

```

```javascript

fetch('/login',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/login',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/login')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/login', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/login");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/login", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /login`

Returns `index.html`, the shell every page route returns. The `login` client
route renders the password prompt, which posts the entered password to the
authentication API, so this route answers an authenticated session with the
same shell it gives an anonymous one.

<h3 id="serve-the-spa-shell-where-the-sign-in-page-is-rendered.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the my-albums page.

<a id="opIdmy_albums"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /my-albums

```

```http
GET /my-albums HTTP/1.1

```

```javascript

fetch('/my-albums',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/my-albums',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/my-albums')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/my-albums', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/my-albums");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/my-albums", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /my-albums`

Returns the shared `index.html` shell for the `my-albums` client route. The
album list itself comes from the albums API route, which reads the album
index, so this route performs no lookup of its own.

<h3 id="serve-the-spa-shell-for-the-my-albums-page.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for a my-albums view path resolved by the client.

<a id="opIdmy_albums_view"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /my-albums/view/{path}

```

```http
GET /my-albums/view/{path} HTTP/1.1

```

```javascript

fetch('/my-albums/view/{path}',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/my-albums/view/{path}',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/my-albums/view/{path}')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/my-albums/view/{path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/my-albums/view/{path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/my-albums/view/{path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /my-albums/view/{path}`

Returns `index.html` for `/my-albums/view/<path..>` at any depth. The captured
path is bound and discarded; the client router resolves the view
(`view/:assetId`) from the URL, so the server performs no lookup.

<h3 id="serve-the-spa-shell-for-a-my-albums-view-path-resolved-by-the-client.-parameters">Parameters</h3>

| Name | In   | Type   | Required | Description                                                                              |
| ---- | ---- | ------ | -------- | ---------------------------------------------------------------------------------------- |
| path | path | string | true     | View path below /my-albums/view/; served the SPA shell and resolved by the client router |

<h3 id="serve-the-spa-shell-for-a-my-albums-view-path-resolved-by-the-client.-responses">Responses</h3>

| Status | Meaning                                                                  | Description          | Schema |
| ------ | ------------------------------------------------------------------------ | -------------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | None   |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Redirect to the sign-in page.

<a id="opIdredirect_to_login"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /redirect-to-login

```

```http
GET /redirect-to-login HTTP/1.1

```

```javascript

fetch('/redirect-to-login',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/redirect-to-login',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/redirect-to-login')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/redirect-to-login', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/redirect-to-login");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/redirect-to-login", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /redirect-to-login`

Answers 303 See Other with a `Location: /login` header and an empty body. The
client that follows the redirect receives the SPA shell from the sign-in page
route, which renders the password prompt.

<h3 id="redirect-to-the-sign-in-page.-responses">Responses</h3>

| Status | Meaning                                                        | Description        | Schema |
| ------ | -------------------------------------------------------------- | ------------------ | ------ |
| 303    | [See Other](https://tools.ietf.org/html/rfc7231#section-6.4.4) | Redirect to /login | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the first-admin registration page.

<a id="opIdregister"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /register

```

```http
GET /register HTTP/1.1

```

```javascript

fetch('/register',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/register',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/register')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/register', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/register");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/register", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /register`

Returns `index.html` like every other page route. The client boot guard forces
this page on an empty store with `--bootstrap-admin`; without a backend route
here a browser reload on `/register` answers 404 instead of the shell.

<h3 id="serve-the-spa-shell-for-the-first-admin-registration-page.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the service worker registration script.

<a id="opIdsregister_sw"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /registerSW.js

```

```http
GET /registerSW.js HTTP/1.1

```

```javascript

fetch('/registerSW.js',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/registerSW.js',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/registerSW.js')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/registerSW.js', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/registerSW.js");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/registerSW.js", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /registerSW.js`

Returns `registerSW.js` from the frontend build — the embedded asset in a
build with `embed-frontend`, otherwise `<web_root>/registerSW.js` — with the
content type guessed from the `.js` extension. The browser calls it to
register `/serviceWorker.js`.

Errors: 404 frontend build without the embedded asset — 500 open of
`<web_root>/registerSW.js` failed.

<h3 id="serve-the-service-worker-registration-script.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                        | Schema |
| ------ | -------------------------------------------------------------------------- | ---------------------------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Service worker registration script | None   |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                          | None   |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                     | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the service worker script.

<a id="opIdservice_worker"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /serviceWorker.js

```

```http
GET /serviceWorker.js HTTP/1.1

```

```javascript

fetch('/serviceWorker.js',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/serviceWorker.js',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/serviceWorker.js')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/serviceWorker.js', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/serviceWorker.js");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/serviceWorker.js", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /serviceWorker.js`

Returns `serviceWorker.js` from the frontend build — the embedded asset in a
build with `embed-frontend`, otherwise `<web_root>/serviceWorker.js` — with
the content type guessed from the `.js` extension. The script the browser
executes for this origin installs a `fetch` listener.

Errors: 404 frontend build without the embedded asset — 500 open of
`<web_root>/serviceWorker.js` failed.

<h3 id="serve-the-service-worker-script.-responses">Responses</h3>

| Status | Meaning                                                                    | Description           | Schema |
| ------ | -------------------------------------------------------------------------- | --------------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | Service worker script | None   |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found             | None   |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error        | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the settings path.

<a id="opIdsetting"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /setting

```

```http
GET /setting HTTP/1.1

```

```javascript

fetch('/setting',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/setting',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/setting')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/setting', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/setting");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/setting", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /setting`

Returns the same `index.html` as the other page routes, from the embedded
asset or from `<web_root>/index.html`.

Corner cases: The client route table has no `/setting` record, so the shell
loads and the client has no view to render for that path.

<h3 id="serve-the-spa-shell-for-the-settings-path.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for a share path.

<a id="opIdshare"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /share/{path}

```

```http
GET /share/{path} HTTP/1.1

```

```javascript

fetch('/share/{path}',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/share/{path}',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/share/{path}')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/share/{path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/share/{path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/share/{path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /share/{path}`

Returns `index.html` for `/share/<path..>` at any depth. The captured path is
bound and discarded; the client route splits `<albumId>-<shareId>` out of the
URL and resolves the pair through the share API, so the server performs no
lookup.

Corner cases: Every path below `/share/` gets the shell, including one the
client router cannot split into an album and share id.

<h3 id="serve-the-spa-shell-for-a-share-path.-parameters">Parameters</h3>

| Name | In   | Type   | Required | Description                                                                       |
| ---- | ---- | ------ | -------- | --------------------------------------------------------------------------------- |
| path | path | string | true     | Share path below /share/; the client router splits the album and share id from it |

<h3 id="serve-the-spa-shell-for-a-share-path.-responses">Responses</h3>

| Status | Meaning                                                                  | Description          | Schema |
| ------ | ------------------------------------------------------------------------ | -------------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | None   |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the shares page.

<a id="opIdshares"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /shares

```

```http
GET /shares HTTP/1.1

```

```javascript

fetch('/shares',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/shares',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/shares')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/shares', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/shares");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/shares", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /shares`

Returns the shared `index.html` shell for the `shares` client route. The path
is fixed and carries no parameters, so this route performs no lookup of its
own.

<h3 id="serve-the-spa-shell-for-the-shares-page.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the tags page.

<a id="opIdtags"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /tags

```

```http
GET /tags HTTP/1.1

```

```javascript

fetch('/tags',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/tags',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/tags')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/tags', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/tags");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/tags", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /tags`

Returns the shared `index.html` shell for the `tags` client route. The tag
list the page shows comes from the tags API route, so this route performs no
lookup of its own.

<h3 id="serve-the-spa-shell-for-the-tags-page.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the timeline page.

<a id="opIdtimeline"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /timeline

```

```http
GET /timeline HTTP/1.1

```

```javascript

fetch('/timeline',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/timeline',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/timeline')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/timeline', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/timeline");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/timeline", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /timeline`

Returns `index.html` for the `timeline` client route, the shell every page
route returns. The timeline's rows, albums and scrollbar come from the
separate `/get/...` API routes that read the metadata database, so this route
performs no lookup of its own.

<h3 id="serve-the-spa-shell-for-the-timeline-page.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for a timeline view path resolved by the client.

<a id="opIdtimeline_view"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /timeline/view/{path}

```

```http
GET /timeline/view/{path} HTTP/1.1

```

```javascript

fetch('/timeline/view/{path}',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/timeline/view/{path}',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/timeline/view/{path}')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/timeline/view/{path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/timeline/view/{path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/timeline/view/{path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /timeline/view/{path}`

Returns `index.html` for `/timeline/view/<path..>` at any depth. The captured
path is bound and discarded: the client router resolves the view
(`view/:assetId`) from the URL and then reads the asset through the API
routes, so the server performs no lookup.

Corner cases: Every path below `/timeline/view/` gets the shell, including one
the client router cannot resolve into an asset id.

<h3 id="serve-the-spa-shell-for-a-timeline-view-path-resolved-by-the-client.-parameters">Parameters</h3>

| Name | In   | Type   | Required | Description                                                                             |
| ---- | ---- | ------ | -------- | --------------------------------------------------------------------------------------- |
| path | path | string | true     | View path below /timeline/view/; served the SPA shell and resolved by the client router |

<h3 id="serve-the-spa-shell-for-a-timeline-view-path-resolved-by-the-client.-responses">Responses</h3>

| Status | Meaning                                                                  | Description          | Schema |
| ------ | ------------------------------------------------------------------------ | -------------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | None   |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the trash page.

<a id="opIdtrashed"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /trashed

```

```http
GET /trashed HTTP/1.1

```

```javascript

fetch('/trashed',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/trashed',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/trashed')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/trashed', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/trashed");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/trashed", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /trashed`

Returns the shared `index.html` shell for the `trashed` client route. The
trashed content the page shows is read through the separate API routes, so
this route performs no lookup of its own.

<h3 id="serve-the-spa-shell-for-the-trash-page.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for a trash view path resolved by the client.

<a id="opIdtrashed_view"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /trashed/view/{path}

```

```http
GET /trashed/view/{path} HTTP/1.1

```

```javascript

fetch('/trashed/view/{path}',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/trashed/view/{path}',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/trashed/view/{path}')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/trashed/view/{path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/trashed/view/{path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/trashed/view/{path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /trashed/view/{path}`

Returns `index.html` for `/trashed/view/<path..>` at any depth. The captured
path is bound and discarded; the client router resolves the view
(`view/:assetId`) from the URL, so the server performs no lookup.

Corner cases: Every path below `/trashed/view/` gets the shell, including one
the client router cannot resolve into an asset id.

<h3 id="serve-the-spa-shell-for-a-trash-view-path-resolved-by-the-client.-parameters">Parameters</h3>

| Name | In   | Type   | Required | Description                                                                            |
| ---- | ---- | ------ | -------- | -------------------------------------------------------------------------------------- |
| path | path | string | true     | View path below /trashed/view/; served the SPA shell and resolved by the client router |

<h3 id="serve-the-spa-shell-for-a-trash-view-path-resolved-by-the-client.-responses">Responses</h3>

| Status | Meaning                                                                  | Description          | Schema |
| ------ | ------------------------------------------------------------------------ | -------------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | None   |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Bodiless 401 probe for diagnostics.

<a id="opIdunauthorized"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /unauthorized

```

```http
GET /unauthorized HTTP/1.1

```

```javascript

fetch('/unauthorized',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/unauthorized',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/unauthorized')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/unauthorized', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/unauthorized");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/unauthorized", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /unauthorized`

Returns the status alone — no body and no `Location` header — so the browser
renders its own error page for it. Nothing navigates here: no route redirects
to this path and it is not a login page; it exists so monitoring and tests can
observe a bare 401.

Corner cases: Every request to this path gets that status; the SPA shell is
never returned here.

Errors: 401 always returned, whatever the request carries.

<h3 id="bodiless-401-probe-for-diagnostics.-responses">Responses</h3>

| Status | Meaning                                                         | Description         | Schema |
| ------ | --------------------------------------------------------------- | ------------------- | ------ |
| 401    | [Unauthorized](https://tools.ietf.org/html/rfc7235#section-3.1) | Unauthorized status | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for the videos page.

<a id="opIdvideos"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /videos

```

```http
GET /videos HTTP/1.1

```

```javascript

fetch('/videos',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/videos',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/videos')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/videos', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/videos");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/videos", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /videos`

Returns the shared `index.html` shell for the `videos` client route — the
embedded asset in a build with `embed-frontend`, otherwise
`<web_root>/index.html`. The video list itself comes from the separate API
routes, so this route performs no lookup of its own.

<h3 id="serve-the-spa-shell-for-the-videos-page.-responses">Responses</h3>

| Status | Meaning                                                 | Description     | Schema |
| ------ | ------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1) | SPA page (HTML) | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for a videos view path resolved by the client.

<a id="opIdvideos_view"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /videos/view/{path}

```

```http
GET /videos/view/{path} HTTP/1.1

```

```javascript

fetch('/videos/view/{path}',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/videos/view/{path}',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/videos/view/{path}')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/videos/view/{path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/videos/view/{path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/videos/view/{path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /videos/view/{path}`

Returns `index.html` for `/videos/view/<path..>` at any depth. The captured
path is bound and discarded; the client router resolves the view
(`view/:assetId`) from the URL, so the server performs no lookup.

Corner cases: Every path below `/videos/view/` gets the shell, including one
the client router cannot resolve into an asset id.

<h3 id="serve-the-spa-shell-for-a-videos-view-path-resolved-by-the-client.-parameters">Parameters</h3>

| Name | In   | Type   | Required | Description                                                                           |
| ---- | ---- | ------ | -------- | ------------------------------------------------------------------------------------- |
| path | path | string | true     | View path below /videos/view/; served the SPA shell and resolved by the client router |

<h3 id="serve-the-spa-shell-for-a-videos-view-path-resolved-by-the-client.-responses">Responses</h3>

| Status | Meaning                                                                  | Description          | Schema |
| ------ | ------------------------------------------------------------------------ | -------------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                  | SPA page (HTML)      | None   |
| 422    | [Unprocessable Entity](https://tools.ietf.org/html/rfc2518#section-10.3) | Unprocessable entity | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for a one-segment album path, 404 for anything else.

<a id="opIdalbum_page"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /{dynamic_album_id}

```

```http
GET /{dynamic_album_id} HTTP/1.1

```

```javascript

fetch('/{dynamic_album_id}',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/{dynamic_album_id}',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/{dynamic_album_id}')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/{dynamic_album_id}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/{dynamic_album_id}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/{dynamic_album_id}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /{dynamic_album_id}`

The one-segment matcher returns `index.html` when the captured segment starts
with `album-`; the prefix is the only server-side check and no album record is
read. Any other one-segment top-level path answers 404 with the JSON error
body the shared error type produces.

Corner cases: Multi-segment paths are left to the rank-11 catch-all. Among the
one-segment page and asset routes mounted at the same rank, this matcher comes
first in mount order, so a request for `/videos`, `/favicon.ico`,
`/registerSW.js` or `/serviceWorker.js` is answered here and 404s.

Errors: 404 captured segment does not start with `album-`.

<h3 id="serve-the-spa-shell-for-a-one-segment-album-path,-404-for-anything-else.-parameters">Parameters</h3>

| Name             | In   | Type   | Required | Description                                             |
| ---------------- | ---- | ------ | -------- | ------------------------------------------------------- |
| dynamic_album_id | path | string | true     | One-segment path served only when it starts with album- |

<h3 id="serve-the-spa-shell-for-a-one-segment-album-path,-404-for-anything-else.-responses">Responses</h3>

| Status | Meaning                                                        | Description     | Schema |
| ------ | -------------------------------------------------------------- | --------------- | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)        | SPA page (HTML) | None   |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4) | Not found       | None   |

<aside class="success">
This operation does not require authentication
</aside>

## Serve the SPA shell for unmatched paths, verifying album paths first.

<a id="opIdspa_fallback"></a>

> Code samples

```shell
# You can also use wget
curl -X GET /{path}

```

```http
GET /{path} HTTP/1.1

```

```javascript

fetch('/{path}',
{
  method: 'GET'

})
.then(function(res) {
    return res.json();
}).then(function(body) {
    console.log(body);
});

```

```ruby
require 'rest-client'
require 'json'

result = RestClient.get '/{path}',
  params: {
  }

p JSON.parse(result)

```

```python
import requests

r = requests.get('/{path}')

print(r.json())

```

```php
<?php

require 'vendor/autoload.php';

$client = new \GuzzleHttp\Client();

// Define array of request body.
$request_body = array();

try {
    $response = $client->request('GET','/{path}', array(
        'headers' => $headers,
        'json' => $request_body,
       )
    );
    print_r($response->getBody()->getContents());
 }
 catch (\GuzzleHttp\Exception\BadResponseException $e) {
    // handle exception or api errors.
    print_r($e->getMessage());
 }

 // ...

```

```java
URL obj = new URL("/{path}");
HttpURLConnection con = (HttpURLConnection) obj.openConnection();
con.setRequestMethod("GET");
int responseCode = con.getResponseCode();
BufferedReader in = new BufferedReader(
    new InputStreamReader(con.getInputStream()));
String inputLine;
StringBuffer response = new StringBuffer();
while ((inputLine = in.readLine()) != null) {
    response.append(inputLine);
}
in.close();
System.out.println(response.toString());

```

```go
package main

import (
       "bytes"
       "net/http"
)

func main() {

    data := bytes.NewBuffer([]byte{jsonReq})
    req, err := http.NewRequest("GET", "/{path}", data)
    req.Header = headers

    client := &http.Client{}
    resp, err := client.Do(req)
    // ...
}

```

`GET /{path}`

Returns `index.html` for every path no other route matches. A path starting
with `album/` is checked first: the remainder must be an existing album record
in the metadata database.

Corner cases: Rank 11 puts this route last, so the page routes and the API
routes take precedence over it. Paths under the API and asset prefixes
(`get/`, `post/`, `put/`, `delete/`, `object/`, `assets/`) are refused before
the shell: they are forwarded API misses (e.g. a missing required query
param), not page navigations. The album check covers the `album/` prefix only;
any other multi-segment path gets the shell without a database read.

Errors: 404 path under an API or asset prefix, or `/album/<album-id>` names no
album record — 500 metadata database read, blocking task, or shell file
failure.

<h3 id="serve-the-spa-shell-for-unmatched-paths,-verifying-album-paths-first.-parameters">Parameters</h3>

| Name | In   | Type   | Required | Description                                                                                             |
| ---- | ---- | ------ | -------- | ------------------------------------------------------------------------------------------------------- |
| path | path | string | true     | Remaining unmatched path served with the SPA shell; album/ paths are checked against the database first |

<h3 id="serve-the-spa-shell-for-unmatched-paths,-verifying-album-paths-first.-responses">Responses</h3>

| Status | Meaning                                                                    | Description                                            | Schema |
| ------ | -------------------------------------------------------------------------- | ------------------------------------------------------ | ------ |
| 200    | [OK](https://tools.ietf.org/html/rfc7231#section-6.3.1)                    | SPA fallback — serves index.html for Vue Router routes | None   |
| 404    | [Not Found](https://tools.ietf.org/html/rfc7231#section-6.5.4)             | Not found                                              | None   |
| 500    | [Internal Server Error](https://tools.ietf.org/html/rfc7231#section-6.6.1) | Internal error                                         | None   |

<aside class="success">
This operation does not require authentication
</aside>

# Schemas

<h2 id="tocS_AdminConfigExportResponse">AdminConfigExportResponse</h2>
<!-- backwards compatibility -->
<a id="schemaadminconfigexportresponse"></a>
<a id="schema_AdminConfigExportResponse"></a>
<a id="tocSadminconfigexportresponse"></a>
<a id="tocsadminconfigexportresponse"></a>

```json
{
  "config": {
    "allowRegistration": true,
    "autoRenameUploads": true,
    "fsNotifyWatcher": true,
    "maxUploadSize": 0,
    "normalizeUploadFilenames": true,
    "readOnlyMode": true,
    "uploadFolder": "string",
    "useClientTimestampInfo": true,
    "validateUploadContent": true
  },
  "scope": "string",
  "version": 0
}

```

### Properties

| Name    | Type                                                  | Required | Restrictions | Description                                                                                                          |
| ------- | ----------------------------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------- |
| config  | [RuntimeConfigDocument](#schemaruntimeconfigdocument) | true     | none         | The runtime-tier subset of the configuration, shared by the admin PUT<br>response and the versioned export envelope. |
| scope   | string                                                | true     | none         | none                                                                                                                 |
| version | integer(int32)                                        | true     | none         | none                                                                                                                 |

<h2 id="tocS_AdminConfigUpdateResponse">AdminConfigUpdateResponse</h2>
<!-- backwards compatibility -->
<a id="schemaadminconfigupdateresponse"></a>
<a id="schema_AdminConfigUpdateResponse"></a>
<a id="tocSadminconfigupdateresponse"></a>
<a id="tocsadminconfigupdateresponse"></a>

```json
{
  "config": {
    "allowRegistration": true,
    "autoRenameUploads": true,
    "fsNotifyWatcher": true,
    "maxUploadSize": 0,
    "normalizeUploadFilenames": true,
    "readOnlyMode": true,
    "uploadFolder": "string",
    "useClientTimestampInfo": true,
    "validateUploadContent": true
  },
  "restartRequired": [
    "string"
  ]
}

```

### Properties

| Name            | Type                                                  | Required | Restrictions | Description                                                                                                          |
| --------------- | ----------------------------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------- |
| config          | [RuntimeConfigDocument](#schemaruntimeconfigdocument) | true     | none         | The runtime-tier subset of the configuration, shared by the admin PUT<br>response and the versioned export envelope. |
| restartRequired | [string]                                              | true     | none         | none                                                                                                                 |

<h2 id="tocS_AdminDeleteUserShareRequest">AdminDeleteUserShareRequest</h2>
<!-- backwards compatibility -->
<a id="schemaadmindeleteusersharerequest"></a>
<a id="schema_AdminDeleteUserShareRequest"></a>
<a id="tocSadmindeleteusersharerequest"></a>
<a id="tocsadmindeleteusersharerequest"></a>

```json
{
  "recipient": "string",
  "sharer": "string",
  "subject": {
    "type": "root"
  }
}

```

Body for `DELETE /delete/admin/user-shares`: the full user-share key. Admins
may remove any row (cleanup for disabled sharers); v1 user shares carry no
adjustable permission, so delete is the only remediation.

### Properties

| Name      | Type                                        | Required | Restrictions | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| --------- | ------------------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| recipient | string                                      | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| sharer    | string                                      | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| subject   | [UserShareSubject](#schemausersharesubject) | true     | none         | What a user share covers. `Album` carries the stable dir-album id, never a<br>path.<br><br>The wire form is adjacently tagged (`{"type": "root"}` /<br>`{"type": "album", "albumId": "<id>"}`): the same shape the user-share<br>routes accept and return, so request and response never diverge. Rows<br>written before the unification (external tagging and/or the old<br>`grantor`/`grantee` key names) are still readable through the legacy<br>fallback in `storage::user_shares::decode_user_share`; new rows are always<br>written in this form. |

<h2 id="tocS_AlbumIndexState">AlbumIndexState</h2>
<!-- backwards compatibility -->
<a id="schemaalbumindexstate"></a>
<a id="schema_AlbumIndexState"></a>
<a id="tocSalbumindexstate"></a>
<a id="tocsalbumindexstate"></a>

```json
"idle"

```

### Properties

| Name        | Type   | Required | Restrictions | Description |
| ----------- | ------ | -------- | ------------ | ----------- |
| *anonymous* | string | false    | none         | none        |

#### Enumerated Values

| Property    | Value     |
| ----------- | --------- |
| *anonymous* | idle      |
| *anonymous* | running   |
| *anonymous* | completed |
| *anonymous* | canceled  |
| *anonymous* | failed    |

<h2 id="tocS_AlbumIndexStatus">AlbumIndexStatus</h2>
<!-- backwards compatibility -->
<a id="schemaalbumindexstatus"></a>
<a id="schema_AlbumIndexStatus"></a>
<a id="tocSalbumindexstatus"></a>
<a id="tocsalbumindexstatus"></a>

```json
{
  "cancelRequested": true,
  "failed": 0,
  "failedPaths": [
    "string"
  ],
  "finishedAt": 0,
  "matched": 0,
  "processed": 0,
  "root": "string",
  "scanned": 0,
  "startedAt": 0,
  "state": "idle"
}

```

### Properties

| Name            | Type                                      | Required | Restrictions | Description                                                    |
| --------------- | ----------------------------------------- | -------- | ------------ | -------------------------------------------------------------- |
| cancelRequested | boolean                                   | true     | none         | none                                                           |
| failed          | integer(int64)                            | true     | none         | none                                                           |
| failedPaths     | [string]                                  | false    | none         | Paths of files that failed to index, capped to a bounded size. |
| finishedAt      | integer,null(int64)                       | false    | none         | none                                                           |
| matched         | integer(int64)                            | true     | none         | none                                                           |
| processed       | integer(int64)                            | true     | none         | none                                                           |
| root            | string,null                               | false    | none         | none                                                           |
| scanned         | integer(int64)                            | true     | none         | none                                                           |
| startedAt       | integer,null(int64)                       | false    | none         | none                                                           |
| state           | [AlbumIndexState](#schemaalbumindexstate) | true     | none         | none                                                           |

<h2 id="tocS_AlbumInfo">AlbumInfo</h2>
<!-- backwards compatibility -->
<a id="schemaalbuminfo"></a>
<a id="schema_AlbumInfo"></a>
<a id="tocSalbuminfo"></a>
<a id="tocsalbuminfo"></a>

```json
{
  "albumId": "string",
  "albumName": "string",
  "dirPath": "string",
  "grantedBy": "string",
  "owner": "string",
  "parentAlbumId": "string",
  "root": "string",
  "shareList": {
    "property1": {
      "description": "string",
      "exp": 0,
      "hasPassword": true,
      "keyFingerprint": "string",
      "showDownload": true,
      "showMetadata": true,
      "showUpload": true
    },
    "property2": {
      "description": "string",
      "exp": 0,
      "hasPassword": true,
      "keyFingerprint": "string",
      "showDownload": true,
      "showMetadata": true,
      "showUpload": true
    }
  }
}

```

### Properties

| Name                       | Type                          | Required | Restrictions | Description                                                                                                                                                       |
| -------------------------- | ----------------------------- | -------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| albumId                    | string                        | true     | none         | none                                                                                                                                                              |
| albumName                  | string,null                   | false    | none         | none                                                                                                                                                              |
| dirPath                    | string,null                   | false    | none         | none                                                                                                                                                              |
| grantedBy                  | string,null                   | false    | none         | Sharer id when this is a foreign personal album kept solely because<br>of a live read user share; `null` for the caller's own and global albums.                  |
| owner                      | string,null                   | false    | none         | Owner user id for personal albums; `None` for global albums.                                                                                                      |
| parentAlbumId              | string,null                   | false    | none         | Album ID of the direct parent directory album, or `None` for top-level<br>dir albums and all user-created albums.                                                 |
| root                       | string,null                   | false    | none         | Root namespace of the album: `"global"` for the public tree or<br>`"personal"` for a per-user area. `None` when the album lives outside<br>both configured roots. |
| shareList                  | object                        | true     | none         | none                                                                                                                                                              |
| » **additionalProperties** | [ShareInfo](#schemashareinfo) | false    | none         | One album's share entry as served to clients: the policy plus presence of<br>a password, never the secret itself.                                                 |

<h2 id="tocS_AppConfig">AppConfig</h2>
<!-- backwards compatibility -->
<a id="schemaappconfig"></a>
<a id="schema_AppConfig"></a>
<a id="tocSappconfig"></a>
<a id="tocsappconfig"></a>

```json
{
  "address": "string",
  "allowRegistration": true,
  "authKey": "string",
  "autoRenameUploads": true,
  "bootstrapAdmin": true,
  "dataHome": "string",
  "fsNotifyWatcher": true,
  "imagePath": "string",
  "indexBackstopIntervalSecs": 0,
  "loginIpBaseBanSecs": 0,
  "loginIpLongBaseBanSecs": 0,
  "loginIpLongMaxBanSecs": 0,
  "loginIpLongMaxFailures": 0,
  "loginIpLongWindowSecs": 0,
  "loginIpMaxBanSecs": 0,
  "loginIpMaxFailures": 0,
  "loginIpWindowSecs": 0,
  "loginUserLongBaseBanSecs": 0,
  "loginUserLongMaxBanSecs": 0,
  "loginUserLongMaxFailures": 0,
  "loginUserLongWindowSecs": 0,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "port": 0,
  "readOnlyMode": true,
  "trivialPasswords": true,
  "trustProxyForwardedFor": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "usersHome": "string",
  "validateUploadContent": true
}

```

### Properties

| Name                      | Type           | Required | Restrictions | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| ------------------------- | -------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| address                   | string         | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| allowRegistration         | boolean        | false    | none         | Allow self-registration via `POST /post/users/register` without an<br>invite token. Default off: registration then requires a valid invite.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| authKey                   | string,null    | false    | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| autoRenameUploads         | boolean        | false    | none         | Sanitize unsafe uploaded filenames automatically (strip forbidden<br>characters, prefix reserved Windows names, fall back to<br>`upload-{uuid}.{ext}` when nothing survives). When false, any file<br>whose name cannot be kept as-is is rejected with a 400 error. Always<br>on by default — matches the previous `auto_rename=true` upload query<br>default.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| bootstrapAdmin            | boolean        | false    | none         | Enable the online first-admin bootstrap window. While set **and the<br>user store is empty**, unauthenticated `POST /post/users/bootstrap`<br>enrolls the first admin; until then `POST /post/users/authenticate` takes<br>the unknown-user path and every guarded route refuses with<br>`No administrator enrolled` (the refusal names the bootstrap<br>endpoint while the window is open). Default<br>off: a fresh install answers 401 everywhere until an operator opts<br>in (or provisions the store via the `picasu-cmd` CLI). Enabling<br>the flag against an existing user store makes the server refuse<br>to start. WARN-logged at boot whenever set.                                                                                                                                                                                                                                                                            |
| dataHome                  | string,null    | false    | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| fsNotifyWatcher           | boolean        | false    | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| imagePath                 | string,null    | false    | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| indexBackstopIntervalSecs | integer(int64) | false    | none         | Periodic full-scan backstop interval in seconds. `0` (the default)<br>disables the backstop. Host-only: the loop is started at boot and<br>reads this value once.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| loginIpBaseBanSecs        | integer(int64) | false    | none         | See [`Self::login_ip_window_secs`].                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| loginIpLongBaseBanSecs    | integer(int64) | false    | none         | See [`Self::login_ip_long_window_secs`].                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| loginIpLongMaxBanSecs     | integer(int64) | false    | none         | See [`Self::login_ip_long_window_secs`].                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| loginIpLongMaxFailures    | integer(int32) | false    | none         | See [`Self::login_ip_long_window_secs`].                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| loginIpLongWindowSecs     | integer(int64) | false    | none         | Login throttle IP-long daily bucket: paced spraying ceiling across<br>many usernames from one source. Host-only (restart required).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| loginIpMaxBanSecs         | integer(int64) | false    | none         | See [`Self::login_ip_window_secs`].                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| loginIpMaxFailures        | integer(int32) | false    | none         | See [`Self::login_ip_window_secs`].                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| loginIpWindowSecs         | integer(int64) | false    | none         | Login throttle IP-short burst bucket: `login_ip_max_failures`<br>failures within `login_ip_window_secs` open a ban of<br>`login_ip_base_ban_secs`, doubling per further pair of failures up<br>to `login_ip_max_ban_secs`. Host-only (restart required).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| loginUserLongBaseBanSecs  | integer(int64) | false    | none         | See [`Self::login_user_long_window_secs`].                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| loginUserLongMaxBanSecs   | integer(int64) | false    | none         | See [`Self::login_user_long_window_secs`].                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| loginUserLongMaxFailures  | integer(int32) | false    | none         | See [`Self::login_user_long_window_secs`].                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| loginUserLongWindowSecs   | integer(int64) | false    | none         | Login throttle user-long daily bucket: per-account ceiling catching<br>low-and-slow attacks, keyed on the claimed name even when unknown.<br>Host-only (restart required).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| maxUploadSize             | integer(int64) | false    | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| normalizeUploadFilenames  | boolean        | false    | none         | NFC-normalize uploaded filenames so macOS NFD names collapse onto<br>their composed form. Optional (unlike the always-on sanitization tiers).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| port                      | integer(int32) | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| readOnlyMode              | boolean        | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| trivialPasswords          | boolean        | false    | none         | Disable the default password-strength checks (length floor/ceiling,<br>blocklist, user-id and pattern rules) for new passwords. Default<br>off. Only for development, throwaway installs, or tests that must<br>use weak fixtures — the bypass is warn-logged at first use.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| trustProxyForwardedFor    | boolean        | false    | none         | Trust the `X-Forwarded-For` header when keying the login throttle<br>(leftmost entry, only when it parses as an IP address). Default off:<br>the header is client-spoofable, so only a reverse-proxy deployment<br>that strips or overwrites it may enable this. Host-only (restart<br>required).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| uploadFolder              | string         | false    | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| useClientTimestampInfo    | boolean        | false    | none         | Trust the `lastModified` the upload client sends with each file. When<br>enabled, the value is used as the stored file modification time but<br>clamped to `[1970-01-01, now + 24h]` so a broken client clock cannot<br>push an undated file (e.g. a screenshot) into year 1970 or the distant<br>future. Disabled by default: the server uses `now()` instead of the<br>provided value, since a client's clock or timezone cannot be relied on.<br>Only affects files without embedded metadata: photos with a<br>`DateTimeOriginal` EXIF tag keep their EXIF-derived date regardless.<br>See `backend/src/router/post/post_upload.rs`<br>(`resolve_upload_timestamp`).                                                                                                                                                                                                                                                                   |
| usersHome                 | string,null    | false    | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| validateUploadContent     | boolean        | false    | none         | Cross-check uploaded content against the type its declared<br>`Content-Type` implies. The declared extension yields the expected<br>format from the supported-format table; the content is then identified<br>and the two are compared. See `backend/src/process/format.rs`.<br><br>Content that cannot be identified at all is always rejected, with or<br>without this setting: there is no way to tell whether such bytes are<br>what the extension claims. This setting governs only the mismatch case,<br>where the content *is* identified but is not the type the extension<br>claims — for example a video uploaded with an image content type, or an<br>image named with the wrong extension. Enabled (the default) rejects<br>those with `400 InvalidInput`; disabling it stores the file anyway, which<br>misdescribes it and leaves the indexer trusting a wrong extension. Only<br>disable this to tolerate mislabeled files. |

<h2 id="tocS_AssignAlbumData">AssignAlbumData</h2>
<!-- backwards compatibility -->
<a id="schemaassignalbumdata"></a>
<a id="schema_AssignAlbumData"></a>
<a id="tocSassignalbumdata"></a>
<a id="tocsassignalbumdata"></a>

```json
{
  "albumId": "string",
  "assetId": "string",
  "onConflict": "skip"
}

```

Request body for `PUT /put/assign_album`. Strict: unknown fields (including
the legacy multi-alias `alias` path) are rejected rather than ignored.

### Properties

| Name       | Type                            | Required | Restrictions | Description                                                                                                                                                                                                                                                                                              |
| ---------- | ------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| albumId    | string                          | true     | none         | Destination album ID; must be a filesystem-backed directory album<br>(manual albums are rejected with 400).                                                                                                                                                                                              |
| assetId    | string                          | true     | none         | Path-primary asset ID. The handler resolves the record and its<br>physical path via `ASSET_BY_ID`, allowing independent<br>movement of same-hash files.                                                                                                                                                  |
| onConflict | [OnConflict](#schemaonconflict) | true     | none         | Filename-collision strategy for moves and uploads: `skip` leaves an<br>existing destination untouched (the source stays put, outcome `skipped`);<br>`rename` lands the file under a unique suffixed name (outcome<br>`renamedFrom`). Required on assign with no default; upload defaults to<br>`rename`. |

<h2 id="tocS_AssignOutcome">AssignOutcome</h2>
<!-- backwards compatibility -->
<a id="schemaassignoutcome"></a>
<a id="schema_AssignOutcome"></a>
<a id="tocSassignoutcome"></a>
<a id="tocsassignoutcome"></a>

```json
"moved"

```

The concrete result of a successful assign: `moved`, `renamedFrom` (an
auto-`-001` suffix collision), or `skipped` (destination already exists and
strategy is skip).

### Properties

| Name        | Type   | Required | Restrictions | Description                                                                                                                                                                 |
| ----------- | ------ | -------- | ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| *anonymous* | string | false    | none         | The concrete result of a successful assign: `moved`, `renamedFrom` (an<br>auto-`-001` suffix collision), or `skipped` (destination already exists and<br>strategy is skip). |

#### Enumerated Values

| Property    | Value       |
| ----------- | ----------- |
| *anonymous* | moved       |
| *anonymous* | renamedFrom |
| *anonymous* | skipped     |

<h2 id="tocS_AssignResult">AssignResult</h2>
<!-- backwards compatibility -->
<a id="schemaassignresult"></a>
<a id="schema_AssignResult"></a>
<a id="tocSassignresult"></a>
<a id="tocsassignresult"></a>

```json
{
  "outcome": "moved"
}

```

Outcome of an `assign_album` call, reported to the caller so the UI is never
silent about what happened to the selected item.

### Properties

| Name    | Type                                  | Required | Restrictions | Description                                                                                                                                                                 |
| ------- | ------------------------------------- | -------- | ------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| outcome | [AssignOutcome](#schemaassignoutcome) | true     | none         | The concrete result of a successful assign: `moved`, `renamedFrom` (an<br>auto-`-001` suffix collision), or `skipped` (destination already exists and<br>strategy is skip). |

<h2 id="tocS_AuthKeyResetResponse">AuthKeyResetResponse</h2>
<!-- backwards compatibility -->
<a id="schemaauthkeyresetresponse"></a>
<a id="schema_AuthKeyResetResponse"></a>
<a id="tocSauthkeyresetresponse"></a>
<a id="tocsauthkeyresetresponse"></a>

```json
{
  "hasAuthKey": true
}

```

Result of rotating the JWT signing key. Always true after a successful reset;
the client drives its key-state display off this (the key itself is never
returned).

### Properties

| Name       | Type    | Required | Restrictions | Description |
| ---------- | ------- | -------- | ------------ | ----------- |
| hasAuthKey | boolean | true     | none         | none        |

<h2 id="tocS_BootstrapRequest">BootstrapRequest</h2>
<!-- backwards compatibility -->
<a id="schemabootstraprequest"></a>
<a id="schema_BootstrapRequest"></a>
<a id="tocSbootstraprequest"></a>
<a id="tocsbootstraprequest"></a>

```json
{
  "password": "string",
  "userId": "string"
}

```

Body for `POST /post/users/bootstrap`. There is deliberately no `admin` field:
creation never grants admin through a body flag, and bootstrap always forces
`admin: true`.

### Properties

| Name     | Type   | Required | Restrictions | Description |
| -------- | ------ | -------- | ------------ | ----------- |
| password | string | true     | none         | none        |
| userId   | string | true     | none         | none        |

<h2 id="tocS_CaptchaInfo">CaptchaInfo</h2>
<!-- backwards compatibility -->
<a id="schemacaptchainfo"></a>
<a id="schema_CaptchaInfo"></a>
<a id="tocScaptchainfo"></a>
<a id="tocscaptchainfo"></a>

```json
{}

```

Captcha challenge descriptor, reserved for future brute-force throttling.

Never populated yet: the handler always answers `captcha: null`. Kept as a
named schema so a future challenge can extend it without reshaping the
enrollment response.

### Properties

*None*

<h2 id="tocS_ConfigFieldEntry">ConfigFieldEntry</h2>
<!-- backwards compatibility -->
<a id="schemaconfigfieldentry"></a>
<a id="schema_ConfigFieldEntry"></a>
<a id="tocSconfigfieldentry"></a>
<a id="tocsconfigfieldentry"></a>

```json
{
  "name": "string",
  "requiresRestart": true,
  "source": "string",
  "tier": "string",
  "value": null,
  "writable": true
}

```

One annotated configuration field as returned by `GET /get/admin/config`.

### Properties

| Name            | Type    | Required | Restrictions | Description                                                              |
| --------------- | ------- | -------- | ------------ | ------------------------------------------------------------------------ |
| name            | string  | true     | none         | none                                                                     |
| requiresRestart | boolean | true     | none         | none                                                                     |
| source          | string  | true     | none         | none                                                                     |
| tier            | string  | true     | none         | none                                                                     |
| value           | any     | true     | none         | The live value: scalars for every tier — the schema must not pin a type. |
| writable        | boolean | true     | none         | none                                                                     |

<h2 id="tocS_ConfigResponse">ConfigResponse</h2>
<!-- backwards compatibility -->
<a id="schemaconfigresponse"></a>
<a id="schema_ConfigResponse"></a>
<a id="tocSconfigresponse"></a>
<a id="tocsconfigresponse"></a>

```json
{
  "autoRenameUploads": true,
  "fsNotifyWatcher": true,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "personalAlbumsEnabled": true,
  "readOnlyMode": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "validateUploadContent": true
}

```

### Properties

| Name                     | Type           | Required | Restrictions | Description                                                                                                                                                                                             |
| ------------------------ | -------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| autoRenameUploads        | boolean        | true     | none         | none                                                                                                                                                                                                    |
| fsNotifyWatcher          | boolean        | true     | none         | none                                                                                                                                                                                                    |
| maxUploadSize            | integer(int64) | true     | none         | none                                                                                                                                                                                                    |
| normalizeUploadFilenames | boolean        | true     | none         | none                                                                                                                                                                                                    |
| personalAlbumsEnabled    | boolean        | true     | none         | Whether per-user personal areas are enabled on this server.<br>Boolean only — the host path of the personal-users root is never<br>served (host-only setting), mirroring `uploadFolder` being relative. |
| readOnlyMode             | boolean        | true     | none         | none                                                                                                                                                                                                    |
| uploadFolder             | string         | true     | none         | none                                                                                                                                                                                                    |
| useClientTimestampInfo   | boolean        | true     | none         | none                                                                                                                                                                                                    |
| validateUploadContent    | boolean        | true     | none         | none                                                                                                                                                                                                    |

<h2 id="tocS_CreateDirAlbumData">CreateDirAlbumData</h2>
<!-- backwards compatibility -->
<a id="schemacreatediralbumdata"></a>
<a id="schema_CreateDirAlbumData"></a>
<a id="tocScreatediralbumdata"></a>
<a id="tocscreatediralbumdata"></a>

```json
{
  "name": "string",
  "parentAlbumId": "string"
}

```

### Properties

| Name          | Type   | Required | Restrictions | Description |
| ------------- | ------ | -------- | ------------ | ----------- |
| name          | string | true     | none         | none        |
| parentAlbumId | string | true     | none         | none        |

<h2 id="tocS_CreateInviteRequest">CreateInviteRequest</h2>
<!-- backwards compatibility -->
<a id="schemacreateinviterequest"></a>
<a id="schema_CreateInviteRequest"></a>
<a id="tocScreateinviterequest"></a>
<a id="tocscreateinviterequest"></a>

```json
{
  "expiresInHours": 0,
  "username": "string"
}

```

Body for `POST /post/invites`.

### Properties

| Name           | Type           | Required | Restrictions | Description                                                                                                                                                                                                                                |
| -------------- | -------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| expiresInHours | integer(int64) | true     | none         | Lifetime of the invite in hours, required: `0` means the invite<br>never expires, `1`–`8760` (one year) lands on that deadline.<br>Negative values and values past one year are rejected. Pass 168 for<br>the conventional 7-day lifetime. |
| username       | string,null    | false    | none         | Optional user id the invite is bound to. Trimmed; empty or<br>missing means unbound. Validated as a user id.                                                                                                                               |

<h2 id="tocS_CreateInviteResponse">CreateInviteResponse</h2>
<!-- backwards compatibility -->
<a id="schemacreateinviteresponse"></a>
<a id="schema_CreateInviteResponse"></a>
<a id="tocScreateinviteresponse"></a>
<a id="tocscreateinviteresponse"></a>

```json
{
  "invite": {
    "createdBy": "string",
    "expiresAt": 0,
    "id": "string",
    "prefix": "string",
    "usedBy": "string",
    "username": "string"
  },
  "token": "string"
}

```

Response for `POST /post/invites`.

### Properties

| Name   | Type                            | Required | Restrictions | Description                                                                                                     |
| ------ | ------------------------------- | -------- | ------------ | --------------------------------------------------------------------------------------------------------------- |
| invite | [InviteView](#schemainviteview) | true     | none         | The stored invite as it appears in listings (no token material).                                                |
| token  | string                          | true     | none         | Plaintext invite token — returned exactly once and never stored;<br>it cannot be recovered after this response. |

<h2 id="tocS_CreateShare">CreateShare</h2>
<!-- backwards compatibility -->
<a id="schemacreateshare"></a>
<a id="schema_CreateShare"></a>
<a id="tocScreateshare"></a>
<a id="tocscreateshare"></a>

```json
{
  "albumId": "string",
  "description": "string",
  "exp": 0,
  "password": "string",
  "showDownload": true,
  "showMetadata": true,
  "showUpload": true
}

```

### Properties

| Name         | Type           | Required | Restrictions | Description |
| ------------ | -------------- | -------- | ------------ | ----------- |
| albumId      | string         | true     | none         | none        |
| description  | string         | true     | none         | none        |
| exp          | integer(int64) | true     | none         | none        |
| password     | string,null    | false    | none         | none        |
| showDownload | boolean        | true     | none         | none        |
| showMetadata | boolean        | true     | none         | none        |
| showUpload   | boolean        | true     | none         | none        |

<h2 id="tocS_CreateShareResponse">CreateShareResponse</h2>
<!-- backwards compatibility -->
<a id="schemacreateshareresponse"></a>
<a id="schema_CreateShareResponse"></a>
<a id="tocScreateshareresponse"></a>
<a id="tocscreateshareresponse"></a>

```json
{
  "fingerprint": "string",
  "link": "string"
}

```

Response payload for `POST /post/create_share`: the freshly minted bearer
(`link`) plus its non-secret fingerprint (`fingerprint`). The bearer is used
to build/show the share link; the fingerprint is the management handle for
edit/delete/reveal.

### Properties

| Name        | Type   | Required | Restrictions | Description |
| ----------- | ------ | -------- | ------------ | ----------- |
| fingerprint | string | true     | none         | none        |
| link        | string | true     | none         | none        |

<h2 id="tocS_CreateUserShareRequest">CreateUserShareRequest</h2>
<!-- backwards compatibility -->
<a id="schemacreateusersharerequest"></a>
<a id="schema_CreateUserShareRequest"></a>
<a id="tocScreateusersharerequest"></a>
<a id="tocscreateusersharerequest"></a>

```json
{
  "recipient": "string",
  "subject": {
    "type": "root"
  }
}

```

Body for `POST /post/user-shares`. There is deliberately no `sharer` field:
the sharer is always the session caller (creation requires caller == sharer),
so a caller cannot mint a user share on another user's tree. A body naming
`sharer` is rejected by `deny_unknown_fields`. The subject uses the shared
[`UserShareSubject`] wire form (`{"type": "root"}` or
`{"type": "album", "albumId": "<id>"}`); V1 carries no expiry, password, or
group flags.

### Properties

| Name      | Type                                        | Required | Restrictions | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| --------- | ------------------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| recipient | string                                      | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| subject   | [UserShareSubject](#schemausersharesubject) | true     | none         | What a user share covers. `Album` carries the stable dir-album id, never a<br>path.<br><br>The wire form is adjacently tagged (`{"type": "root"}` /<br>`{"type": "album", "albumId": "<id>"}`): the same shape the user-share<br>routes accept and return, so request and response never diverge. Rows<br>written before the unification (external tagging and/or the old<br>`grantor`/`grantee` key names) are still readable through the legacy<br>fallback in `storage::user_shares::decode_user_share`; new rows are always<br>written in this form. |

<h2 id="tocS_DataBaseTimestampReturn">DataBaseTimestampReturn</h2>
<!-- backwards compatibility -->
<a id="schemadatabasetimestampreturn"></a>
<a id="schema_DataBaseTimestampReturn"></a>
<a id="tocSdatabasetimestampreturn"></a>
<a id="tocsdatabasetimestampreturn"></a>

```json
{
  "abstractData": {},
  "assetId": "string",
  "coverHash": "string",
  "timestamp": 0,
  "token": "string"
}

```

### Properties

| Name         | Type           | Required | Restrictions | Description                                                                                                                                                               |
| ------------ | -------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| abstractData | object         | true     | none         | none                                                                                                                                                                      |
| assetId      | string         | true     | none         | Path-primary asset ID.                                                                                                                                                    |
| coverHash    | string,null    | false    | none         | For albums: the cover image's content hash (used for compressed<br>thumbnail URL construction and token validation). `None` for media<br>items or albums without a cover. |
| timestamp    | integer(int64) | true     | none         | none                                                                                                                                                                      |
| token        | string         | true     | none         | none                                                                                                                                                                      |

<h2 id="tocS_DeleteList">DeleteList</h2>
<!-- backwards compatibility -->
<a id="schemadeletelist"></a>
<a id="schema_DeleteList"></a>
<a id="tocSdeletelist"></a>
<a id="tocsdeletelist"></a>

```json
{
  "assetIds": [
    "string"
  ],
  "timestamp": 0
}

```

### Properties

| Name      | Type           | Required | Restrictions | Description                                                                                                                               |
| --------- | -------------- | -------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------- |
| assetIds  | [string]       | true     | none         | Asset IDs to delete. Each asset is resolved via `ASSET_BY_ID` by its<br>`asset_id` key. The asset file and sidecar are removed from disk. |
| timestamp | integer(int64) | true     | none         | none                                                                                                                                      |

<h2 id="tocS_DeleteShare">DeleteShare</h2>
<!-- backwards compatibility -->
<a id="schemadeleteshare"></a>
<a id="schema_DeleteShare"></a>
<a id="tocSdeleteshare"></a>
<a id="tocsdeleteshare"></a>

```json
{
  "albumId": "string",
  "shareId": "string"
}

```

### Properties

| Name    | Type   | Required | Restrictions | Description |
| ------- | ------ | -------- | ------------ | ----------- |
| albumId | string | true     | none         | none        |
| shareId | string | true     | none         | none        |

<h2 id="tocS_DisplayElement">DisplayElement</h2>
<!-- backwards compatibility -->
<a id="schemadisplayelement"></a>
<a id="schema_DisplayElement"></a>
<a id="tocSdisplayelement"></a>
<a id="tocsdisplayelement"></a>

```json
{
  "displayHeight": 0,
  "displayWidth": 0
}

```

### Properties

| Name          | Type           | Required | Restrictions | Description |
| ------------- | -------------- | -------- | ------------ | ----------- |
| displayHeight | integer(int32) | true     | none         | none        |
| displayWidth  | integer(int32) | true     | none         | none        |

<h2 id="tocS_EditFlagsData">EditFlagsData</h2>
<!-- backwards compatibility -->
<a id="schemaeditflagsdata"></a>
<a id="schema_EditFlagsData"></a>
<a id="tocSeditflagsdata"></a>
<a id="tocseditflagsdata"></a>

```json
{
  "indexArray": [
    0
  ],
  "isTrashed": true,
  "timestamp": 0
}

```

### Properties

| Name       | Type           | Required | Restrictions | Description |
| ---------- | -------------- | -------- | ------------ | ----------- |
| indexArray | [integer]      | true     | none         | none        |
| isTrashed  | boolean,null   | false    | none         | none        |
| timestamp  | integer(int64) | true     | none         | none        |

<h2 id="tocS_EditRatingData">EditRatingData</h2>
<!-- backwards compatibility -->
<a id="schemaeditratingdata"></a>
<a id="schema_EditRatingData"></a>
<a id="tocSeditratingdata"></a>
<a id="tocseditratingdata"></a>

```json
{
  "indexArray": [
    0
  ],
  "rating": 0,
  "timestamp": 0
}

```

### Properties

| Name       | Type                | Required | Restrictions | Description                        |
| ---------- | ------------------- | -------- | ------------ | ---------------------------------- |
| indexArray | [integer]           | true     | none         | none                               |
| rating     | integer,null(int32) | false    | none         | Rating value 0–5, or null to clear |
| timestamp  | integer(int64)      | true     | none         | none                               |

<h2 id="tocS_EditShare">EditShare</h2>
<!-- backwards compatibility -->
<a id="schemaeditshare"></a>
<a id="schema_EditShare"></a>
<a id="tocSeditshare"></a>
<a id="tocseditshare"></a>

```json
{
  "albumId": "string",
  "share": {
    "createdBy": "string",
    "description": "string",
    "exp": 0,
    "password": "string",
    "showDownload": true,
    "showMetadata": true,
    "showUpload": true,
    "url": "string"
  }
}

```

### Properties

| Name    | Type                  | Required | Restrictions | Description |
| ------- | --------------------- | -------- | ------------ | ----------- |
| albumId | string                | true     | none         | none        |
| share   | [Share](#schemashare) | true     | none         | none        |

<h2 id="tocS_EditTagsData">EditTagsData</h2>
<!-- backwards compatibility -->
<a id="schemaedittagsdata"></a>
<a id="schema_EditTagsData"></a>
<a id="tocSedittagsdata"></a>
<a id="tocsedittagsdata"></a>

```json
{
  "addTagsArray": [
    "string"
  ],
  "indexArray": [
    0
  ],
  "removeTagsArray": [
    "string"
  ],
  "timestamp": 0
}

```

### Properties

| Name            | Type           | Required | Restrictions | Description |
| --------------- | -------------- | -------- | ------------ | ----------- |
| addTagsArray    | [string]       | true     | none         | none        |
| indexArray      | [integer]      | true     | none         | none        |
| removeTagsArray | [string]       | true     | none         | none        |
| timestamp       | integer(int64) | true     | none         | none        |

<h2 id="tocS_FsCompletion">FsCompletion</h2>
<!-- backwards compatibility -->
<a id="schemafscompletion"></a>
<a id="schema_FsCompletion"></a>
<a id="tocSfscompletion"></a>
<a id="tocsfscompletion"></a>

```json
{
  "children": [
    "string"
  ],
  "is_default": true,
  "roots": [
    "string"
  ]
}

```

### Properties

| Name       | Type     | Required | Restrictions | Description |
| ---------- | -------- | -------- | ------------ | ----------- |
| children   | [string] | true     | none         | none        |
| is_default | boolean  | true     | none         | none        |
| roots      | [string] | true     | none         | none        |

<h2 id="tocS_IndexAlbumRequest">IndexAlbumRequest</h2>
<!-- backwards compatibility -->
<a id="schemaindexalbumrequest"></a>
<a id="schema_IndexAlbumRequest"></a>
<a id="tocSindexalbumrequest"></a>
<a id="tocsindexalbumrequest"></a>

```json
{
  "album": "string",
  "clear": true,
  "root": "string"
}

```

### Properties

| Name  | Type        | Required | Restrictions | Description                                                                                                                                                                                       |
| ----- | ----------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| album | string      | true     | none         | none                                                                                                                                                                                              |
| clear | boolean     | false    | none         | When true, drop all asset tables (and clear the in-memory tree and the<br>directory-album cache) before indexing, so the scan rebuilds from an<br>empty state instead of merging into stale rows. |
| root  | string,null | false    | none         | Optional scan root selector: `"global"`, `"personal"`, or<br>`"auto"` (default) preserving the image-then-users probe order.                                                                      |

<h2 id="tocS_InviteLimits">InviteLimits</h2>
<!-- backwards compatibility -->
<a id="schemainvitelimits"></a>
<a id="schema_InviteLimits"></a>
<a id="tocSinvitelimits"></a>
<a id="tocsinvitelimits"></a>

```json
{
  "maxExpiryHours": 0
}

```

Invite creation limits for the admin console.

### Properties

| Name           | Type           | Required | Restrictions | Description                                                                                                                |
| -------------- | -------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------- |
| maxExpiryHours | integer(int64) | true     | none         | Longest `expiresInHours` `POST /post/invites` accepts (one year).<br>Larger values are 400; `0` still means never expires. |

<h2 id="tocS_InviteView">InviteView</h2>
<!-- backwards compatibility -->
<a id="schemainviteview"></a>
<a id="schema_InviteView"></a>
<a id="tocSinviteview"></a>
<a id="tocsinviteview"></a>

```json
{
  "createdBy": "string",
  "expiresAt": 0,
  "id": "string",
  "prefix": "string",
  "usedBy": "string",
  "username": "string"
}

```

Listing view of an invite: the stored metadata plus the row id (the token
hash). Never contains the token itself.

### Properties

| Name      | Type                | Required | Restrictions | Description                                                                                                         |
| --------- | ------------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------- |
| createdBy | string              | true     | none         | none                                                                                                                |
| expiresAt | integer,null(int64) | false    | none         | none                                                                                                                |
| id        | string              | true     | none         | Row id — blake3 hash hex of the token; identifies the invite for<br>revoke. Preimage-resistant, useless as a token. |
| prefix    | string              | true     | none         | none                                                                                                                |
| usedBy    | string,null         | false    | none         | none                                                                                                                |
| username  | string,null         | false    | none         | none                                                                                                                |

<h2 id="tocS_LoginRequest">LoginRequest</h2>
<!-- backwards compatibility -->
<a id="schemaloginrequest"></a>
<a id="schema_LoginRequest"></a>
<a id="tocSloginrequest"></a>
<a id="tocsloginrequest"></a>

```json
{
  "password": "string",
  "userId": "string"
}

```

Request body for `POST /post/users/authenticate`: a user login object. There
is deliberately no `admin` field: unknown keys are rejected, never honored.

### Properties

| Name     | Type   | Required | Restrictions | Description |
| -------- | ------ | -------- | ------------ | ----------- |
| password | string | true     | none         | none        |
| userId   | string | true     | none         | none        |

<h2 id="tocS_OnConflict">OnConflict</h2>
<!-- backwards compatibility -->
<a id="schemaonconflict"></a>
<a id="schema_OnConflict"></a>
<a id="tocSonconflict"></a>
<a id="tocsonconflict"></a>

```json
"skip"

```

Filename-collision strategy for moves and uploads: `skip` leaves an existing
destination untouched (the source stays put, outcome `skipped`); `rename`
lands the file under a unique suffixed name (outcome `renamedFrom`). Required
on assign with no default; upload defaults to `rename`.

### Properties

| Name        | Type   | Required | Restrictions | Description                                                                                                                                                                                                                                                                                              |
| ----------- | ------ | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| *anonymous* | string | false    | none         | Filename-collision strategy for moves and uploads: `skip` leaves an<br>existing destination untouched (the source stays put, outcome `skipped`);<br>`rename` lands the file under a unique suffixed name (outcome<br>`renamedFrom`). Required on assign with no default; upload defaults to<br>`rename`. |

#### Enumerated Values

| Property    | Value  |
| ----------- | ------ |
| *anonymous* | skip   |
| *anonymous* | rename |

<h2 id="tocS_PartialUpdateConfigRequest">PartialUpdateConfigRequest</h2>
<!-- backwards compatibility -->
<a id="schemapartialupdateconfigrequest"></a>
<a id="schema_PartialUpdateConfigRequest"></a>
<a id="tocSpartialupdateconfigrequest"></a>
<a id="tocspartialupdateconfigrequest"></a>

```json
{
  "address": "string",
  "allowRegistration": true,
  "authKey": "string",
  "autoRenameUploads": true,
  "bootstrapAdmin": true,
  "fsNotifyWatcher": true,
  "loginIpBaseBanSecs": 0,
  "loginIpLongBaseBanSecs": 0,
  "loginIpLongMaxBanSecs": 0,
  "loginIpLongMaxFailures": 0,
  "loginIpLongWindowSecs": 0,
  "loginIpMaxBanSecs": 0,
  "loginIpMaxFailures": 0,
  "loginIpWindowSecs": 0,
  "loginUserLongBaseBanSecs": 0,
  "loginUserLongMaxBanSecs": 0,
  "loginUserLongMaxFailures": 0,
  "loginUserLongWindowSecs": 0,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "port": 0,
  "readOnlyMode": true,
  "trivialPasswords": true,
  "trustProxyForwardedFor": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "validateUploadContent": true
}

```

### Properties

| Name                     | Type                | Required | Restrictions | Description                                                                                                                                                                                             |
| ------------------------ | ------------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| address                  | string,null         | false    | none         | Host-only (`PICASU_ADDRESS` / config `server.address`). Any presence<br>in the API body is rejected with 400 and changes nothing.                                                                       |
| allowRegistration        | boolean,null        | false    | none         | Runtime: `None` = don't touch.                                                                                                                                                                          |
| authKey                  | string,null         | false    | none         | Managed, never set: the signing key lives in the owner-only secrets<br>file. Any presence in the API body is rejected with 400; rotate it<br>with `POST /post/config/auth-key/reset`.                   |
| autoRenameUploads        | boolean,null        | false    | none         | none                                                                                                                                                                                                    |
| bootstrapAdmin           | boolean,null        | false    | none         | Host-only (`--bootstrap-admin` / `PICASU_BOOTSTRAP_ADMIN` / config<br>`gallery.bootstrap_admin`). Any presence in the API body is rejected<br>with 400 and changes nothing.                             |
| fsNotifyWatcher          | boolean,null        | false    | none         | none                                                                                                                                                                                                    |
| loginIpBaseBanSecs       | integer,null(int64) | false    | none         | Host-only login-throttle knob (`PICASU_LOGIN_IP_BASE_BAN_SECS` /<br>config `server.login_ip_base_ban_secs`). Any presence in the API body<br>is rejected with 400 and changes nothing.                  |
| loginIpLongBaseBanSecs   | integer,null(int64) | false    | none         | Host-only login-throttle knob<br>(`PICASU_LOGIN_IP_LONG_BASE_BAN_SECS` / config<br>`server.login_ip_long_base_ban_secs`). Any presence in the API body<br>is rejected with 400 and changes nothing.     |
| loginIpLongMaxBanSecs    | integer,null(int64) | false    | none         | Host-only login-throttle knob<br>(`PICASU_LOGIN_IP_LONG_MAX_BAN_SECS` / config<br>`server.login_ip_long_max_ban_secs`). Any presence in the API body is<br>rejected with 400 and changes nothing.       |
| loginIpLongMaxFailures   | integer,null(int32) | false    | none         | Host-only login-throttle knob<br>(`PICASU_LOGIN_IP_LONG_MAX_FAILURES` / config<br>`server.login_ip_long_max_failures`). Any presence in the API body<br>is rejected with 400 and changes nothing.       |
| loginIpLongWindowSecs    | integer,null(int64) | false    | none         | Host-only login-throttle knob<br>(`PICASU_LOGIN_IP_LONG_WINDOW_SECS` / config<br>`server.login_ip_long_window_secs`). Any presence in the API body is<br>rejected with 400 and changes nothing.         |
| loginIpMaxBanSecs        | integer,null(int64) | false    | none         | Host-only login-throttle knob (`PICASU_LOGIN_IP_MAX_BAN_SECS` /<br>config `server.login_ip_max_ban_secs`). Any presence in the API body<br>is rejected with 400 and changes nothing.                    |
| loginIpMaxFailures       | integer,null(int32) | false    | none         | Host-only login-throttle knob (`PICASU_LOGIN_IP_MAX_FAILURES` /<br>config `server.login_ip_max_failures`). Any presence in the API body<br>is rejected with 400 and changes nothing.                    |
| loginIpWindowSecs        | integer,null(int64) | false    | none         | Host-only login-throttle knob (`PICASU_LOGIN_IP_WINDOW_SECS` /<br>config `server.login_ip_window_secs`). Any presence in the API body<br>is rejected with 400 and changes nothing.                      |
| loginUserLongBaseBanSecs | integer,null(int64) | false    | none         | Host-only login-throttle knob<br>(`PICASU_LOGIN_USER_LONG_BASE_BAN_SECS` / config<br>`server.login_user_long_base_ban_secs`). Any presence in the API body<br>is rejected with 400 and changes nothing. |
| loginUserLongMaxBanSecs  | integer,null(int64) | false    | none         | Host-only login-throttle knob<br>(`PICASU_LOGIN_USER_LONG_MAX_BAN_SECS` / config<br>`server.login_user_long_max_ban_secs`). Any presence in the API body<br>is rejected with 400 and changes nothing.   |
| loginUserLongMaxFailures | integer,null(int32) | false    | none         | Host-only login-throttle knob<br>(`PICASU_LOGIN_USER_LONG_MAX_FAILURES` / config<br>`server.login_user_long_max_failures`). Any presence in the API body<br>is rejected with 400 and changes nothing.   |
| loginUserLongWindowSecs  | integer,null(int64) | false    | none         | Host-only login-throttle knob<br>(`PICASU_LOGIN_USER_LONG_WINDOW_SECS` / config<br>`server.login_user_long_window_secs`). Any presence in the API body<br>is rejected with 400 and changes nothing.     |
| maxUploadSize            | integer,null(int64) | false    | none         | `None` = don't touch. Integer bytes, at least 1MiB.                                                                                                                                                     |
| normalizeUploadFilenames | boolean,null        | false    | none         | none                                                                                                                                                                                                    |
| port                     | integer,null(int32) | false    | none         | Host-only (`PICASU_PORT` / config `server.port`). Any presence<br>in the API body is rejected with 400 and changes nothing.                                                                             |
| readOnlyMode             | boolean,null        | false    | none         | none                                                                                                                                                                                                    |
| trivialPasswords         | boolean,null        | false    | none         | Host-only (`--trivial-passwords` / `PICASU_TRIVIAL_PASSWORDS` /<br>config `gallery.trivial_passwords`). Any presence in the API body is<br>rejected with 400 and changes nothing.                       |
| trustProxyForwardedFor   | boolean,null        | false    | none         | Host-only (`PICASU_TRUST_PROXY_FORWARDED_FOR` / config<br>`server.trust_proxy_forwarded_for`). Any presence in the API body is<br>rejected with 400 and changes nothing.                                |
| uploadFolder             | string,null         | false    | none         | `None` = don't touch; `Some("")` resets to the default ("uploads").                                                                                                                                     |
| useClientTimestampInfo   | boolean,null        | false    | none         | none                                                                                                                                                                                                    |
| validateUploadContent    | boolean,null        | false    | none         | none                                                                                                                                                                                                    |

<h2 id="tocS_Prefetch">Prefetch</h2>
<!-- backwards compatibility -->
<a id="schemaprefetch"></a>
<a id="schema_Prefetch"></a>
<a id="tocSprefetch"></a>
<a id="tocsprefetch"></a>

```json
{
  "dataLength": 0,
  "locateTo": 0,
  "timestamp": 0
}

```

### Properties

| Name       | Type           | Required | Restrictions | Description |
| ---------- | -------------- | -------- | ------------ | ----------- |
| dataLength | integer        | true     | none         | none        |
| locateTo   | integer,null   | false    | none         | none        |
| timestamp  | integer(int64) | true     | none         | none        |

<h2 id="tocS_PrefetchReturn">PrefetchReturn</h2>
<!-- backwards compatibility -->
<a id="schemaprefetchreturn"></a>
<a id="schema_PrefetchReturn"></a>
<a id="tocSprefetchreturn"></a>
<a id="tocsprefetchreturn"></a>

```json
{
  "prefetch": {
    "dataLength": 0,
    "locateTo": 0,
    "timestamp": 0
  },
  "resolvedShareOpt": {
    "albumId": "string",
    "albumTitle": "string",
    "share": {
      "createdBy": "string",
      "description": "string",
      "exp": 0,
      "password": "string",
      "showDownload": true,
      "showMetadata": true,
      "showUpload": true,
      "url": "string"
    }
  },
  "token": "string"
}

```

### Properties

| Name             | Type                        | Required | Restrictions | Description |
| ---------------- | --------------------------- | -------- | ------------ | ----------- |
| prefetch         | [Prefetch](#schemaprefetch) | true     | none         | none        |
| resolvedShareOpt | any                         | false    | none         | none        |

oneOf

| Name          | Type                                  | Required | Restrictions | Description |
| ------------- | ------------------------------------- | -------- | ------------ | ----------- |
| » *anonymous* | [ResolvedShare](#schemaresolvedshare) | false    | none         | none        |

xor

| Name          | Type | Required | Restrictions | Description |
| ------------- | ---- | -------- | ------------ | ----------- |
| » *anonymous* | null | false    | none         | none        |

continued

| Name  | Type   | Required | Restrictions | Description |
| ----- | ------ | -------- | ------------ | ----------- |
| token | string | true     | none         | none        |

<h2 id="tocS_RegisterRequest">RegisterRequest</h2>
<!-- backwards compatibility -->
<a id="schemaregisterrequest"></a>
<a id="schema_RegisterRequest"></a>
<a id="tocSregisterrequest"></a>
<a id="tocsregisterrequest"></a>

```json
{
  "invite": "string",
  "password": "string",
  "userId": "string"
}

```

Body for `POST /post/users/register`. There is deliberately no `admin` field:
registration always creates standard users; elevation is
`PUT /put/users/admin` only.

### Properties

| Name     | Type        | Required | Restrictions | Description                                                                                                                                                       |
| -------- | ----------- | -------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| invite   | string,null | false    | none         | Single-use invite token. Required while `allowRegistration` is off<br>and the caller holds no admin session; ignored while it is on or<br>the caller is an admin. |
| password | string      | true     | none         | none                                                                                                                                                              |
| userId   | string      | true     | none         | none                                                                                                                                                              |

<h2 id="tocS_RenewHashToken">RenewHashToken</h2>
<!-- backwards compatibility -->
<a id="schemarenewhashtoken"></a>
<a id="schema_RenewHashToken"></a>
<a id="tocSrenewhashtoken"></a>
<a id="tocsrenewhashtoken"></a>

```json
{
  "expiredHashToken": "string"
}

```

### Properties

| Name             | Type   | Required | Restrictions | Description |
| ---------------- | ------ | -------- | ------------ | ----------- |
| expiredHashToken | string | true     | none         | none        |

<h2 id="tocS_RenewHashTokenReturn">RenewHashTokenReturn</h2>
<!-- backwards compatibility -->
<a id="schemarenewhashtokenreturn"></a>
<a id="schema_RenewHashTokenReturn"></a>
<a id="tocSrenewhashtokenreturn"></a>
<a id="tocsrenewhashtokenreturn"></a>

```json
{
  "token": "string"
}

```

### Properties

| Name  | Type   | Required | Restrictions | Description |
| ----- | ------ | -------- | ------------ | ----------- |
| token | string | true     | none         | none        |

<h2 id="tocS_RenewTimestampToken">RenewTimestampToken</h2>
<!-- backwards compatibility -->
<a id="schemarenewtimestamptoken"></a>
<a id="schema_RenewTimestampToken"></a>
<a id="tocSrenewtimestamptoken"></a>
<a id="tocsrenewtimestamptoken"></a>

```json
{
  "token": "string"
}

```

### Properties

| Name  | Type   | Required | Restrictions | Description |
| ----- | ------ | -------- | ------------ | ----------- |
| token | string | true     | none         | none        |

<h2 id="tocS_RenewTimestampTokenReturn">RenewTimestampTokenReturn</h2>
<!-- backwards compatibility -->
<a id="schemarenewtimestamptokenreturn"></a>
<a id="schema_RenewTimestampTokenReturn"></a>
<a id="tocSrenewtimestamptokenreturn"></a>
<a id="tocsrenewtimestamptokenreturn"></a>

```json
{
  "token": "string"
}

```

### Properties

| Name  | Type   | Required | Restrictions | Description |
| ----- | ------ | -------- | ------------ | ----------- |
| token | string | true     | none         | none        |

<h2 id="tocS_ResolvedShare">ResolvedShare</h2>
<!-- backwards compatibility -->
<a id="schemaresolvedshare"></a>
<a id="schema_ResolvedShare"></a>
<a id="tocSresolvedshare"></a>
<a id="tocsresolvedshare"></a>

```json
{
  "albumId": "string",
  "albumTitle": "string",
  "share": {
    "createdBy": "string",
    "description": "string",
    "exp": 0,
    "password": "string",
    "showDownload": true,
    "showMetadata": true,
    "showUpload": true,
    "url": "string"
  }
}

```

### Properties

| Name       | Type                  | Required | Restrictions | Description |
| ---------- | --------------------- | -------- | ------------ | ----------- |
| albumId    | string                | true     | none         | none        |
| albumTitle | string,null           | false    | none         | none        |
| share      | [Share](#schemashare) | true     | none         | none        |

<h2 id="tocS_RevokeUserShareRequest">RevokeUserShareRequest</h2>
<!-- backwards compatibility -->
<a id="schemarevokeusersharerequest"></a>
<a id="schema_RevokeUserShareRequest"></a>
<a id="tocSrevokeusersharerequest"></a>
<a id="tocsrevokeusersharerequest"></a>

```json
{
  "recipient": "string",
  "subject": {
    "type": "root"
  }
}

```

Body for `DELETE /delete/user-shares`: the recipient and subject of the
caller's own user share to revoke. There is no `sharer` field — revocation is
caller-keyed, so only the caller's own row can match.

### Properties

| Name      | Type                                        | Required | Restrictions | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| --------- | ------------------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| recipient | string                                      | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| subject   | [UserShareSubject](#schemausersharesubject) | true     | none         | What a user share covers. `Album` carries the stable dir-album id, never a<br>path.<br><br>The wire form is adjacently tagged (`{"type": "root"}` /<br>`{"type": "album", "albumId": "<id>"}`): the same shape the user-share<br>routes accept and return, so request and response never diverge. Rows<br>written before the unification (external tagging and/or the old<br>`grantor`/`grantee` key names) are still readable through the legacy<br>fallback in `storage::user_shares::decode_user_share`; new rows are always<br>written in this form. |

<h2 id="tocS_RotateImageRequest">RotateImageRequest</h2>
<!-- backwards compatibility -->
<a id="schemarotateimagerequest"></a>
<a id="schema_RotateImageRequest"></a>
<a id="tocSrotateimagerequest"></a>
<a id="tocsrotateimagerequest"></a>

```json
{
  "assetId": "string"
}

```

### Properties

| Name    | Type   | Required | Restrictions | Description                     |
| ------- | ------ | -------- | ------------ | ------------------------------- |
| assetId | string | true     | none         | Asset ID of the image to rotate |

<h2 id="tocS_Row">Row</h2>
<!-- backwards compatibility -->
<a id="schemarow"></a>
<a id="schema_Row"></a>
<a id="tocSrow"></a>
<a id="tocsrow"></a>

```json
{
  "displayElements": [
    {
      "displayHeight": 0,
      "displayWidth": 0
    }
  ],
  "end": 0,
  "rowIndex": 0,
  "start": 0
}

```

### Properties

| Name            | Type                                      | Required | Restrictions | Description |
| --------------- | ----------------------------------------- | -------- | ------------ | ----------- |
| displayElements | [[DisplayElement](#schemadisplayelement)] | true     | none         | none        |
| end             | integer                                   | true     | none         | none        |
| rowIndex        | integer                                   | true     | none         | none        |
| start           | integer                                   | true     | none         | none        |

<h2 id="tocS_RuntimeConfigDocument">RuntimeConfigDocument</h2>
<!-- backwards compatibility -->
<a id="schemaruntimeconfigdocument"></a>
<a id="schema_RuntimeConfigDocument"></a>
<a id="tocSruntimeconfigdocument"></a>
<a id="tocsruntimeconfigdocument"></a>

```json
{
  "allowRegistration": true,
  "autoRenameUploads": true,
  "fsNotifyWatcher": true,
  "maxUploadSize": 0,
  "normalizeUploadFilenames": true,
  "readOnlyMode": true,
  "uploadFolder": "string",
  "useClientTimestampInfo": true,
  "validateUploadContent": true
}

```

The runtime-tier subset of the configuration, shared by the admin PUT response
and the versioned export envelope.

### Properties

| Name                     | Type           | Required | Restrictions | Description |
| ------------------------ | -------------- | -------- | ------------ | ----------- |
| allowRegistration        | boolean        | true     | none         | none        |
| autoRenameUploads        | boolean        | true     | none         | none        |
| fsNotifyWatcher          | boolean        | true     | none         | none        |
| maxUploadSize            | integer(int64) | true     | none         | none        |
| normalizeUploadFilenames | boolean        | true     | none         | none        |
| readOnlyMode             | boolean        | true     | none         | none        |
| uploadFolder             | string         | true     | none         | none        |
| useClientTimestampInfo   | boolean        | true     | none         | none        |
| validateUploadContent    | boolean        | true     | none         | none        |

<h2 id="tocS_ScrollBarData">ScrollBarData</h2>
<!-- backwards compatibility -->
<a id="schemascrollbardata"></a>
<a id="schema_ScrollBarData"></a>
<a id="tocSscrollbardata"></a>
<a id="tocsscrollbardata"></a>

```json
{
  "index": 0,
  "month": 0,
  "year": 0
}

```

### Properties

| Name  | Type    | Required | Restrictions | Description |
| ----- | ------- | -------- | ------------ | ----------- |
| index | integer | true     | none         | none        |
| month | integer | true     | none         | none        |
| year  | integer | true     | none         | none        |

<h2 id="tocS_SelfProfileResponse">SelfProfileResponse</h2>
<!-- backwards compatibility -->
<a id="schemaselfprofileresponse"></a>
<a id="schema_SelfProfileResponse"></a>
<a id="tocSselfprofileresponse"></a>
<a id="tocsselfprofileresponse"></a>

```json
{
  "settings": {},
  "user": {
    "admin": true,
    "home": "string",
    "userId": "string"
  }
}

```

Single self resource returned by `GET /get/self/profile`.

### Properties

| Name     | Type                                              | Required | Restrictions | Description                                                                                                        |
| -------- | ------------------------------------------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------ |
| settings | [SelfProfileSettings](#schemaselfprofilesettings) | true     | none         | Reserved sub-object for future roaming preferences. Empty today: theme and<br>density stay client-only.            |
| user     | [SelfProfileUser](#schemaselfprofileuser)         | true     | none         | The identity half of a self profile: read-only attributes owned by the<br>user store. `home` is `null` when unset. |

<h2 id="tocS_SelfProfileSettings">SelfProfileSettings</h2>
<!-- backwards compatibility -->
<a id="schemaselfprofilesettings"></a>
<a id="schema_SelfProfileSettings"></a>
<a id="tocSselfprofilesettings"></a>
<a id="tocsselfprofilesettings"></a>

```json
{}

```

Reserved sub-object for future roaming preferences. Empty today: theme and
density stay client-only.

### Properties

*None*

<h2 id="tocS_SelfProfileUser">SelfProfileUser</h2>
<!-- backwards compatibility -->
<a id="schemaselfprofileuser"></a>
<a id="schema_SelfProfileUser"></a>
<a id="tocSselfprofileuser"></a>
<a id="tocsselfprofileuser"></a>

```json
{
  "admin": true,
  "home": "string",
  "userId": "string"
}

```

The identity half of a self profile: read-only attributes owned by the user
store. `home` is `null` when unset.

### Properties

| Name   | Type        | Required | Restrictions | Description |
| ------ | ----------- | -------- | ------------ | ----------- |
| admin  | boolean     | true     | none         | none        |
| home   | string,null | false    | none         | none        |
| userId | string      | true     | none         | none        |

<h2 id="tocS_ServerInfo">ServerInfo</h2>
<!-- backwards compatibility -->
<a id="schemaserverinfo"></a>
<a id="schema_ServerInfo"></a>
<a id="tocSserverinfo"></a>
<a id="tocsserverinfo"></a>

```json
{
  "captcha": {},
  "enrolled": true,
  "enrollmentOpen": true
}

```

Anonymous enrollment state for boot routing.

### Properties

| Name    | Type | Required | Restrictions | Description |
| ------- | ---- | -------- | ------------ | ----------- |
| captcha | any  | false    | none         | none        |

oneOf

| Name          | Type                              | Required | Restrictions | Description                                                                                                                                                                                                                                                   |
| ------------- | --------------------------------- | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| » *anonymous* | [CaptchaInfo](#schemacaptchainfo) | false    | none         | Captcha challenge descriptor, reserved for future brute-force throttling.<br><br>Never populated yet: the handler always answers `captcha: null`. Kept as<br>a named schema so a future challenge can extend it without reshaping the<br>enrollment response. |

xor

| Name          | Type | Required | Restrictions | Description |
| ------------- | ---- | -------- | ------------ | ----------- |
| » *anonymous* | null | false    | none         | none        |

continued

| Name           | Type    | Required | Restrictions | Description |
| -------------- | ------- | -------- | ------------ | ----------- |
| enrolled       | boolean | true     | none         | none        |
| enrollmentOpen | boolean | true     | none         | none        |

<h2 id="tocS_SetAlbumCover">SetAlbumCover</h2>
<!-- backwards compatibility -->
<a id="schemasetalbumcover"></a>
<a id="schema_SetAlbumCover"></a>
<a id="tocSsetalbumcover"></a>
<a id="tocssetalbumcover"></a>

```json
{
  "albumId": "string",
  "coverAssetId": "string"
}

```

Payload for updating a specific album's cover image.

### Properties

| Name         | Type   | Required | Restrictions | Description                                  |
| ------------ | ------ | -------- | ------------ | -------------------------------------------- |
| albumId      | string | true     | none         | none                                         |
| coverAssetId | string | true     | none         | The `asset_id` of the image to set as cover. |

<h2 id="tocS_SetAlbumTitle">SetAlbumTitle</h2>
<!-- backwards compatibility -->
<a id="schemasetalbumtitle"></a>
<a id="schema_SetAlbumTitle"></a>
<a id="tocSsetalbumtitle"></a>
<a id="tocssetalbumtitle"></a>

```json
{
  "albumId": "string",
  "title": "string"
}

```

Payload for renaming an album.

### Properties

| Name    | Type        | Required | Restrictions | Description |
| ------- | ----------- | -------- | ------------ | ----------- |
| albumId | string      | true     | none         | none        |
| title   | string,null | false    | none         | none        |

<h2 id="tocS_SetUserAdminRequest">SetUserAdminRequest</h2>
<!-- backwards compatibility -->
<a id="schemasetuseradminrequest"></a>
<a id="schema_SetUserAdminRequest"></a>
<a id="tocSsetuseradminrequest"></a>
<a id="tocssetuseradminrequest"></a>

```json
{
  "admin": true,
  "userId": "string"
}

```

Body for `PUT /put/users/admin`.

### Properties

| Name   | Type    | Required | Restrictions | Description |
| ------ | ------- | -------- | ------------ | ----------- |
| admin  | boolean | true     | none         | none        |
| userId | string  | true     | none         | none        |

<h2 id="tocS_SetUserDefinedDescription">SetUserDefinedDescription</h2>
<!-- backwards compatibility -->
<a id="schemasetuserdefineddescription"></a>
<a id="schema_SetUserDefinedDescription"></a>
<a id="tocSsetuserdefineddescription"></a>
<a id="tocssetuserdefineddescription"></a>

```json
{
  "description": "string",
  "index": 0,
  "timestamp": 0
}

```

### Properties

| Name        | Type           | Required | Restrictions | Description |
| ----------- | -------------- | -------- | ------------ | ----------- |
| description | string,null    | false    | none         | none        |
| index       | integer        | true     | none         | none        |
| timestamp   | integer(int64) | true     | none         | none        |

<h2 id="tocS_SetUserDisabledRequest">SetUserDisabledRequest</h2>
<!-- backwards compatibility -->
<a id="schemasetuserdisabledrequest"></a>
<a id="schema_SetUserDisabledRequest"></a>
<a id="tocSsetuserdisabledrequest"></a>
<a id="tocssetuserdisabledrequest"></a>

```json
{
  "disabled": true,
  "userId": "string"
}

```

Body for `PUT /put/users/disabled`.

### Properties

| Name     | Type    | Required | Restrictions | Description |
| -------- | ------- | -------- | ------------ | ----------- |
| disabled | boolean | true     | none         | none        |
| userId   | string  | true     | none         | none        |

<h2 id="tocS_SetUserPasswordRequest">SetUserPasswordRequest</h2>
<!-- backwards compatibility -->
<a id="schemasetuserpasswordrequest"></a>
<a id="schema_SetUserPasswordRequest"></a>
<a id="tocSsetuserpasswordrequest"></a>
<a id="tocssetuserpasswordrequest"></a>

```json
{
  "newPassword": "string",
  "oldPassword": "string",
  "userId": "string"
}

```

Body for `PUT /put/users/password`.

### Properties

| Name        | Type        | Required | Restrictions | Description |
| ----------- | ----------- | -------- | ------------ | ----------- |
| newPassword | string      | true     | none         | none        |
| oldPassword | string,null | false    | none         | none        |
| userId      | string      | true     | none         | none        |

<h2 id="tocS_SetUserSharingRequest">SetUserSharingRequest</h2>
<!-- backwards compatibility -->
<a id="schemasetusersharingrequest"></a>
<a id="schema_SetUserSharingRequest"></a>
<a id="tocSsetusersharingrequest"></a>
<a id="tocssetusersharingrequest"></a>

```json
{
  "enabled": true,
  "userId": "string"
}

```

Body for `PUT /put/users/sharing`.

### Properties

| Name    | Type    | Required | Restrictions | Description |
| ------- | ------- | -------- | ------------ | ----------- |
| enabled | boolean | true     | none         | none        |
| userId  | string  | true     | none         | none        |

<h2 id="tocS_Share">Share</h2>
<!-- backwards compatibility -->
<a id="schemashare"></a>
<a id="schema_Share"></a>
<a id="tocSshare"></a>
<a id="tocsshare"></a>

```json
{
  "createdBy": "string",
  "description": "string",
  "exp": 0,
  "password": "string",
  "showDownload": true,
  "showMetadata": true,
  "showUpload": true,
  "url": "string"
}

```

### Properties

| Name         | Type           | Required | Restrictions | Description                                                                                                                                                                                                                                                |
| ------------ | -------------- | -------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| createdBy    | string         | false    | none         | User id that created the share. Server-assigned on create and<br>preserved on edit — never taken from the client, so listings can<br>scope shares to their creator. Defaults empty for payloads that<br>predate the field; every write path overwrites it. |
| description  | string         | true     | none         | none                                                                                                                                                                                                                                                       |
| exp          | integer(int64) | true     | none         | none                                                                                                                                                                                                                                                       |
| password     | string,null    | false    | none         | Share password: an argon2id PHC string for passwords set through the<br>API, or a legacy plaintext value for rows written before hashing.                                                                                                                  |
| showDownload | boolean        | true     | none         | none                                                                                                                                                                                                                                                       |
| showMetadata | boolean        | true     | none         | none                                                                                                                                                                                                                                                       |
| showUpload   | boolean        | true     | none         | none                                                                                                                                                                                                                                                       |
| url          | string         | true     | none         | none                                                                                                                                                                                                                                                       |

<h2 id="tocS_ShareInfo">ShareInfo</h2>
<!-- backwards compatibility -->
<a id="schemashareinfo"></a>
<a id="schema_ShareInfo"></a>
<a id="tocSshareinfo"></a>
<a id="tocsshareinfo"></a>

```json
{
  "description": "string",
  "exp": 0,
  "hasPassword": true,
  "keyFingerprint": "string",
  "showDownload": true,
  "showMetadata": true,
  "showUpload": true
}

```

One album's share entry as served to clients: the policy plus presence of a
password, never the secret itself.

### Properties

| Name           | Type           | Required | Restrictions | Description                                                                                                                  |
| -------------- | -------------- | -------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------- |
| description    | string         | true     | none         | none                                                                                                                         |
| exp            | integer(int64) | true     | none         | none                                                                                                                         |
| hasPassword    | boolean        | true     | none         | Whether a share password is configured; the stored secret never<br>leaves the backend through an album read.                 |
| keyFingerprint | string         | true     | none         | Non-secret handle for the share (blake3 of the bearer token, first<br>16 hex chars). Listings never carry the bearer itself. |
| showDownload   | boolean        | true     | none         | none                                                                                                                         |
| showMetadata   | boolean        | true     | none         | none                                                                                                                         |
| showUpload     | boolean        | true     | none         | none                                                                                                                         |

<h2 id="tocS_ShareTokenReturn">ShareTokenReturn</h2>
<!-- backwards compatibility -->
<a id="schemasharetokenreturn"></a>
<a id="schema_ShareTokenReturn"></a>
<a id="tocSsharetokenreturn"></a>
<a id="tocssharetokenreturn"></a>

```json
{
  "token": "string"
}

```

### Properties

| Name  | Type   | Required | Restrictions | Description |
| ----- | ------ | -------- | ------------ | ----------- |
| token | string | true     | none         | none        |

<h2 id="tocS_TagInfo">TagInfo</h2>
<!-- backwards compatibility -->
<a id="schemataginfo"></a>
<a id="schema_TagInfo"></a>
<a id="tocStaginfo"></a>
<a id="tocstaginfo"></a>

```json
{
  "number": 0,
  "tag": "string"
}

```

### Properties

| Name   | Type    | Required | Restrictions | Description |
| ------ | ------- | -------- | ------------ | ----------- |
| number | integer | true     | none         | none        |
| tag    | string  | true     | none         | none        |

<h2 id="tocS_UnauthorizedBody">UnauthorizedBody</h2>
<!-- backwards compatibility -->
<a id="schemaunauthorizedbody"></a>
<a id="schema_UnauthorizedBody"></a>
<a id="tocSunauthorizedbody"></a>
<a id="tocsunauthorizedbody"></a>

```json
{
  "context": [
    "string"
  ],
  "kind": "Auth",
  "message": "Unauthorized"
}

```

The JSON body of the shared `401 Unauthorized` response.

Every 401 carries an `AppError` serialization: `kind` is always `"Auth"`, and
`retryAfter` never appears on a 401. `message` is the fixed `"Unauthorized"`
string for framework rejections answered by the 401 catcher, and the handler's
reason for credential rejections raised in a handler body.

### Properties

| Name    | Type     | Required | Restrictions | Description                                                                                                                        |
| ------- | -------- | -------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------- |
| context | [string] | true     | none         | Empty on framework rejections; handler context otherwise.                                                                          |
| kind    | string   | true     | none         | The error kind, always `"Auth"` on a 401.                                                                                          |
| message | string   | true     | none         | The fixed `"Unauthorized"` string for framework rejections; the<br>handler's reason for credential rejections raised in a handler. |

<h2 id="tocS_UserListEntry">UserListEntry</h2>
<!-- backwards compatibility -->
<a id="schemauserlistentry"></a>
<a id="schema_UserListEntry"></a>
<a id="tocSuserlistentry"></a>
<a id="tocsuserlistentry"></a>

```json
{
  "admin": true,
  "disabled": true,
  "sharesEnabled": true,
  "userId": "string"
}

```

One entry of `GET /get/users`. An admin caller receives the full record; a
non-admin caller receives `userId` only (role-filtered listing).

### Properties

| Name          | Type    | Required | Restrictions | Description |
| ------------- | ------- | -------- | ------------ | ----------- |
| admin         | boolean | false    | none         | none        |
| disabled      | boolean | false    | none         | none        |
| sharesEnabled | boolean | false    | none         | none        |
| userId        | string  | true     | none         | none        |

<h2 id="tocS_UserShare">UserShare</h2>
<!-- backwards compatibility -->
<a id="schemausershare"></a>
<a id="schema_UserShare"></a>
<a id="tocSusershare"></a>
<a id="tocsusershare"></a>

```json
{
  "permission": "read",
  "recipient": "string",
  "sharer": "string",
  "subject": {
    "type": "root"
  }
}

```

A durable read permission from `sharer` to `recipient`.

### Properties

| Name       | Type                                              | Required | Restrictions | Description                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| ---------- | ------------------------------------------------- | -------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| permission | [UserSharePermission](#schemausersharepermission) | true     | none         | Access a user share conveys. V1 has exactly one value; a stored write<br>permission cannot be decoded, so it cannot be created or revived.                                                                                                                                                                                                                                                                                                                                                                                                               |
| recipient  | string                                            | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| sharer     | string                                            | true     | none         | none                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| subject    | [UserShareSubject](#schemausersharesubject)       | true     | none         | What a user share covers. `Album` carries the stable dir-album id, never a<br>path.<br><br>The wire form is adjacently tagged (`{"type": "root"}` /<br>`{"type": "album", "albumId": "<id>"}`): the same shape the user-share<br>routes accept and return, so request and response never diverge. Rows<br>written before the unification (external tagging and/or the old<br>`grantor`/`grantee` key names) are still readable through the legacy<br>fallback in `storage::user_shares::decode_user_share`; new rows are always<br>written in this form. |

<h2 id="tocS_UserSharePermission">UserSharePermission</h2>
<!-- backwards compatibility -->
<a id="schemausersharepermission"></a>
<a id="schema_UserSharePermission"></a>
<a id="tocSusersharepermission"></a>
<a id="tocsusersharepermission"></a>

```json
"read"

```

Access a user share conveys. V1 has exactly one value; a stored write
permission cannot be decoded, so it cannot be created or revived.

### Properties

| Name        | Type   | Required | Restrictions | Description                                                                                                                                |
| ----------- | ------ | -------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------ |
| *anonymous* | string | false    | none         | Access a user share conveys. V1 has exactly one value; a stored write<br>permission cannot be decoded, so it cannot be created or revived. |

#### Enumerated Values

| Property    | Value |
| ----------- | ----- |
| *anonymous* | read  |

<h2 id="tocS_UserShareSubject">UserShareSubject</h2>
<!-- backwards compatibility -->
<a id="schemausersharesubject"></a>
<a id="schema_UserShareSubject"></a>
<a id="tocSusersharesubject"></a>
<a id="tocsusersharesubject"></a>

```json
{
  "type": "root"
}

```

What a user share covers. `Album` carries the stable dir-album id, never a
path.

The wire form is adjacently tagged (`{"type": "root"}` /
`{"type": "album", "albumId": "<id>"}`): the same shape the user-share routes
accept and return, so request and response never diverge. Rows written before
the unification (external tagging and/or the old `grantor`/`grantee` key
names) are still readable through the legacy fallback in
`storage::user_shares::decode_user_share`; new rows are always written in this
form.

### Properties

oneOf

| Name        | Type   | Required | Restrictions | Description |
| ----------- | ------ | -------- | ------------ | ----------- |
| *anonymous* | object | false    | none         | none        |
| » type      | string | true     | none         | none        |

xor

| Name        | Type   | Required | Restrictions | Description |
| ----------- | ------ | -------- | ------------ | ----------- |
| *anonymous* | object | false    | none         | none        |
| » albumId   | string | true     | none         | none        |
| » type      | string | true     | none         | none        |

#### Enumerated Values

| Property | Value |
| -------- | ----- |
| type     | root  |
| type     | album |

<h2 id="tocS_UserSummary">UserSummary</h2>
<!-- backwards compatibility -->
<a id="schemausersummary"></a>
<a id="schema_UserSummary"></a>
<a id="tocSusersummary"></a>
<a id="tocsusersummary"></a>

```json
{
  "admin": true,
  "disabled": true,
  "sharesEnabled": true,
  "userId": "string"
}

```

Summary of a user record. Password hashes are never exported.

### Properties

| Name          | Type    | Required | Restrictions | Description |
| ------------- | ------- | -------- | ------------ | ----------- |
| admin         | boolean | true     | none         | none        |
| disabled      | boolean | false    | none         | none        |
| sharesEnabled | boolean | false    | none         | none        |
| userId        | string  | true     | none         | none        |
