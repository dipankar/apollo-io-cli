# Deals

Create, update, list, and manage deals.

## deals.create

Create a new deal.

### Command

=== "Subcommand"
    ```bash
    apollo deals create --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec deals.create --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `name` | string | Yes | Deal name |
| `amount` | number | No | Deal amount |
| `deal_stage_id` | string | No | Deal stage ID |
| `account_id` | string | No | Associated account ID |
| `owner_id` | string | No | Owner user ID |
| `closed_date` | string | No | Expected close date |

### Example

```bash
apollo deals create --data '{
  "name": "Enterprise License",
  "amount": 50000,
  "account_id": "acc_abc123"
}'
```

### Response

```json
{
  "success": true,
  "data": {
    "deal": {
      "id": "deal_xyz789",
      "name": "Enterprise License",
      "amount": 50000
    }
  }
}
```

---

## deals.list

List all deals.

### Command

=== "Subcommand"
    ```bash
    apollo deals list
    ```

=== "Exec"
    ```bash
    apollo exec deals.list
    ```

### Example

```bash
apollo deals list
```

### Response

```json
{
  "success": true,
  "data": {
    "deals": [
      {
        "id": "deal_abc",
        "name": "Enterprise Deal",
        "amount": 100000,
        "stage": "Negotiation"
      }
    ]
  }
}
```

---

## deals.get

Get a deal by ID.

### Command

=== "Subcommand"
    ```bash
    apollo deals get --id "<deal_id>"
    ```

=== "Exec"
    ```bash
    apollo exec deals.get --id "<deal_id>"
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Deal ID |

### Example

```bash
apollo deals get --id "deal_xyz789"
```

---

## deals.update

Update an existing deal.

### Command

=== "Subcommand"
    ```bash
    apollo deals update --id "<deal_id>" --data '<json>'
    ```

=== "Exec"
    ```bash
    apollo exec deals.update --id "<deal_id>" --data '<json>'
    ```

### Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `--id` | string | Yes | Deal ID |
| `name` | string | No | Updated name |
| `amount` | number | No | Updated amount |
| `deal_stage_id` | string | No | New stage ID |

### Example

```bash
apollo deals update --id "deal_xyz789" --data '{
  "amount": 75000,
  "deal_stage_id": "stage_closed_won"
}'
```

---

## deals.stages

List all deal stages.

### Command

=== "Subcommand"
    ```bash
    apollo deals stages
    ```

=== "Exec"
    ```bash
    apollo exec deals.stages
    ```

### Example

```bash
apollo deals stages
```

### Response

```json
{
  "success": true,
  "data": {
    "deal_stages": [
      {"id": "stage_discovery", "name": "Discovery"},
      {"id": "stage_proposal", "name": "Proposal"},
      {"id": "stage_negotiation", "name": "Negotiation"},
      {"id": "stage_closed_won", "name": "Closed Won"},
      {"id": "stage_closed_lost", "name": "Closed Lost"}
    ]
  }
}
```
