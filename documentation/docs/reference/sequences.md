# Sequences

Manage email sequences and outreach campaigns.

## sequences.search

Search for sequences.

### Command

=== "Subcommand"
    ```bash
    apollo sequences search --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec sequences.search --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `q_keywords` | string | No | Search keywords |
| `page` | integer | No | Page number |
| `per_page` | integer | No | Results per page |

### Example

```bash
apollo sequences search --data '{
  "q_keywords": "onboarding",
  "per_page": 10
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "emailer_campaigns": [
      {
        "id": "seq_abc123",
        "name": "Customer Onboarding",
        "num_steps": 5
      }
    ]
  }
}
```

---

## sequences.add-contacts

Add contacts to a sequence.

!!! warning "Master Key Required"
    This endpoint requires a master API key.

### Command

=== "Subcommand"
    ```bash
    apollo sequences add-contacts --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec sequences.add-contacts --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `contact_ids` | array | Yes | Contact IDs to add |
| `emailer_campaign_id` | string | Yes | Sequence ID |
| `send_email_from_email_account_id` | string | Yes | Email account ID |

### Example

```bash
apollo sequences add-contacts --data '{
  "contact_ids": ["con_abc", "con_def"],
  "emailer_campaign_id": "seq_xyz",
  "send_email_from_email_account_id": "email_123"
}'
```

---

## sequences.update-status

Update a contact's status in a sequence.

### Command

=== "Subcommand"
    ```bash
    apollo sequences update-status --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec sequences.update-status --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `contact_id` | string | Yes | Contact ID |
| `emailer_campaign_id` | string | Yes | Sequence ID |
| `status` | string | Yes | New status |

### Example

```bash
apollo sequences update-status --data '{
  "contact_id": "con_abc",
  "emailer_campaign_id": "seq_xyz",
  "status": "paused"
}'
```

---

## sequences.emails

Search for outreach emails.

!!! warning "Master Key Required"
    This endpoint requires a master API key.

### Command

=== "Subcommand"
    ```bash
    apollo sequences emails
    ```

=== "Exec"
    ```bash
    apollo exec sequences.emails
    ```

### Example

```bash
apollo sequences emails
```

### Response

```json
{
  "success": true,
  "data": {
    "emailer_messages": [
      {
        "id": "msg_abc",
        "subject": "Welcome to our platform",
        "sent_at": "2024-01-15T10:30:00Z"
      }
    ]
  }
}
```

---

## sequences.email-stats

Get statistics for a specific email.

### Command

=== "Subcommand"
    ```bash
    apollo sequences email-stats --id "<email_id>"
    ```

=== "Exec"
    ```bash
    apollo exec sequences.email-stats --id "<email_id>"
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Email message ID |

### Example

```bash
apollo sequences email-stats --id "msg_abc123"
```

### Response

```json
{
  "success": true,
  "data": {
    "emailer_message": {
      "id": "msg_abc123",
      "subject": "Welcome!",
      "opens": 15,
      "clicks": 5,
      "replies": 2
    }
  }
}
```
