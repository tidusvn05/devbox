# Environment Auto-Detection Specification

## 1. Overview

The auto-detection system is responsible for scanning project directories, parsing configuration files, and identifying connection configurations with minimal user input. This is a core differentiating feature of DevBox.

---

## 2. Detection Pipeline

```
┌─────────────┐    ┌──────────────┐    ┌───────────────┐    ┌──────────────┐
│   Input     │───>│   Scanner    │───>│   Parser      │───>│   Detector   │
│   Source    │    │              │    │               │    │              │
│             │    │ Find config  │    │ Extract key-  │    │ Match to     │
│ - Directory │    │ files in     │    │ value pairs   │    │ connection   │
│ - File      │    │ directory    │    │ and service   │    │ types using  │
│ - Clipboard │    │ tree         │    │ definitions   │    │ patterns     │
│ - Drag&Drop │    │              │    │               │    │              │
└─────────────┘    └──────────────┘    └───────────────┘    └──────┬───────┘
                                                                   │
                   ┌──────────────┐    ┌───────────────┐           │
                   │   Presenter  │<───│   Grouper     │<──────────┘
                   │              │    │               │
                   │ Show results │    │ Group by env  │
                   │ for user     │    │ Deduplicate   │
                   │ confirmation │    │ Score conf.   │
                   └──────────────┘    └───────────────┘
```

---

## 3. File Discovery

### 3.1: Scan Targets

| File Pattern | Parser | Environment Mapping |
|-------------|--------|-------------------|
| `.env` | EnvParser | `local` (default) |
| `.env.local` | EnvParser | `local` |
| `.env.development` | EnvParser | `development` |
| `.env.dev` | EnvParser | `development` |
| `.env.staging` | EnvParser | `staging` |
| `.env.stage` | EnvParser | `staging` |
| `.env.production` | EnvParser | `production` |
| `.env.prod` | EnvParser | `production` |
| `.env.test` | EnvParser | `test` |
| `.env.preview` | EnvParser | `preview` |
| `.env.*.local` | EnvParser | Based on `*` portion |
| `docker-compose.yml` | DockerComposeParser | `local` |
| `docker-compose.yaml` | DockerComposeParser | `local` |
| `docker-compose.*.yml` | DockerComposeParser | Based on `*` portion |
| `compose.yml` / `compose.yaml` | DockerComposeParser | `local` |
| `config/database.yml` | RailsDatabaseParser | Multiple (per YAML key) |
| `settings.py` | DjangoSettingsParser | Depends on `DJANGO_SETTINGS_MODULE` |
| `settings/*.py` | DjangoSettingsParser | Based on filename |
| `application.properties` | SpringBootParser | `default` |
| `application.yml` | SpringBootParser | `default` |
| `application-*.properties` | SpringBootParser | Based on `*` portion |
| `application-*.yml` | SpringBootParser | Based on `*` portion |
| `appsettings.json` | DotNetConfigParser | `default` |
| `appsettings.*.json` | DotNetConfigParser | Based on `*` portion |
| `wrangler.toml` | WranglerParser | Based on `[env.*]` sections |
| `fly.toml` | FlyParser | `production` |
| `vercel.json` | VercelParser | Based on environment config |
| `railway.json` / `railway.toml` | RailwayParser | Based on environment config |

### 3.2: Excluded Directories

The scanner SHALL skip these directories:

```
node_modules/
vendor/
.git/
.svn/
.hg/
__pycache__/
.venv/
venv/
env/              (only if it's a Python virtualenv)
dist/
build/
target/
.next/
.nuxt/
.output/
coverage/
tmp/
temp/
.cache/
```

### 3.3: Scan Depth

- Default max depth: **5 levels** from project root.
- Configurable by user.
- Monorepo support: detect `packages/*/`, `apps/*/` patterns and scan each sub-project.

---

## 4. Environment Variable Detection Patterns

### 4.1: URI-Based Detection

| Pattern (Value) | Detected Type | Confidence |
|----------------|--------------|------------|
| `postgres://...` or `postgresql://...` | PostgreSQL | High |
| `mysql://...` | MySQL | High |
| `mongodb://...` or `mongodb+srv://...` | MongoDB | High |
| `redis://...` | Redis | High |
| `rediss://...` | Redis (TLS) | High |
| `amqp://...` or `amqps://...` | RabbitMQ | High |
| `nats://...` | NATS | High |
| `libsql://...` | Turso | High |
| `memcached://...` | Memcached | High |

### 4.2: Key-Name-Based Detection

| Key Pattern (Regex) | Detected Type | Confidence |
|---------------------|--------------|------------|
| `DATABASE_URL` | Auto-detect from value | High |
| `DB_CONNECTION` | Auto-detect from value | Medium |
| `POSTGRES_*` / `PG_*` / `PGHOST` | PostgreSQL | High |
| `MYSQL_*` | MySQL | High |
| `MONGO_*` / `MONGODB_*` | MongoDB | High |
| `REDIS_*` | Redis | High |
| `VALKEY_*` | Valkey | High |
| `ELASTICSEARCH_*` / `ELASTIC_*` / `ES_*` | Elasticsearch | Medium |
| `RABBITMQ_*` / `AMQP_*` | RabbitMQ | High |
| `KAFKA_*` | Kafka | High |
| `NATS_*` | NATS | High |
| `SMTP_*` / `MAIL_*` / `EMAIL_*` | SMTP | Medium |
| `MEMCACHED_*` / `MEMCACHE_*` | Memcached | Medium |
| `S3_*` / `AWS_S3_*` | S3 | Medium |
| `AWS_ACCESS_KEY_ID` + `AWS_SECRET_ACCESS_KEY` | AWS (S3) | High |
| `CLOUDFLARE_*` / `CF_R2_*` | Cloudflare R2 | High |
| `MINIO_*` | MinIO | High |
| `SUPABASE_*` | Supabase | High |
| `NEON_*` | NeonDB | High |
| `PLANETSCALE_*` | PlanetScale | High |
| `UPSTASH_*` | Upstash | High |
| `TURSO_*` | Turso | High |

### 4.3: Cloud Service Detection (URL-Based)

| URL Pattern | Detected Service | Connection Type |
|------------|-----------------|----------------|
| `*.supabase.co` | Supabase | PostgreSQL + API |
| `*.neon.tech` | NeonDB | PostgreSQL |
| `*.planetscale.com` | PlanetScale | MySQL |
| `*.upstash.io` | Upstash | Redis |
| `*.turso.io` | Turso | LibSQL |
| `*.aivencloud.com` | Aiven | Auto-detect |
| `*.digitaloceanspaces.com` | DO Spaces | S3 |
| `*.r2.cloudflarestorage.com` | Cloudflare R2 | S3 |
| `*.amazonaws.com` | AWS | Auto-detect |
| `*.mongo.cosmos.azure.com` | Azure CosmosDB | MongoDB |
| `*.redis.cache.windows.net` | Azure Cache | Redis |

### 4.4: Variable Grouping

When individual variables are detected (not a URI), the system groups related variables:

```
Group: PostgreSQL Connection
  DB_HOST=localhost        → host
  DB_PORT=5432            → port
  DB_NAME=myapp           → database
  DB_USER=postgres        → username
  DB_PASSWORD=secret      → password (credential)
  DB_SSL=true             → ssl_enabled

Group: S3 Storage
  AWS_ACCESS_KEY_ID=AKIA... → access_key (credential)
  AWS_SECRET_ACCESS_KEY=... → secret_key (credential)
  AWS_REGION=us-east-1      → region
  S3_BUCKET=my-bucket       → bucket
  S3_ENDPOINT=...           → endpoint (optional, for S3-compatible)

Group: SMTP
  SMTP_HOST=smtp.gmail.com → host
  SMTP_PORT=587            → port
  SMTP_USER=user@gmail.com → username
  SMTP_PASS=apppassword    → password (credential)
  SMTP_SSL=true            → ssl_enabled
```

**Grouping Algorithm:**

```
1. Collect all detected variables per environment file
2. For each variable:
   a. If it's a URI → create standalone connection
   b. If it's a key-name match → add to group bucket
3. For each group bucket:
   a. Find the best matching connection type
   b. Map variables to connection config fields
   c. Check completeness (at minimum: host or URI)
   d. Assign confidence score based on completeness
4. Merge standalone + grouped connections
5. Deduplicate (prefer URI-based over grouped)
```

---

## 5. Docker Compose Parsing

### 5.1: Service Detection

```yaml
# Example docker-compose.yml
services:
  db:
    image: postgres:16
    ports:
      - "5432:5432"
    environment:
      POSTGRES_DB: myapp
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: secret

  redis:
    image: redis:7-alpine
    ports:
      - "6379:6379"

  mongo:
    image: mongo:7
    ports:
      - "27017:27017"
    environment:
      MONGO_INITDB_ROOT_USERNAME: admin
      MONGO_INITDB_ROOT_PASSWORD: secret

  minio:
    image: minio/minio
    ports:
      - "9000:9000"
    environment:
      MINIO_ROOT_USER: minioadmin
      MINIO_ROOT_PASSWORD: minioadmin
```

**Detection logic:**

```
For each service in docker-compose:
  1. Identify image name → map to connection type
  2. Extract published port (host port from port mapping)
  3. Extract environment variables → map to credentials
  4. Construct connection config:
     - Host: localhost (docker-compose = local)
     - Port: published port (left side of mapping)
     - Credentials: from environment variables
     - Database: from environment variables
```

### 5.2: Image-to-Type Mapping

| Image Pattern | Connection Type | Credential Variables |
|--------------|----------------|---------------------|
| `postgres:*` / `postgis:*` | PostgreSQL | `POSTGRES_PASSWORD`, `POSTGRES_USER`, `POSTGRES_DB` |
| `mysql:*` / `mariadb:*` | MySQL | `MYSQL_ROOT_PASSWORD`, `MYSQL_USER`, `MYSQL_PASSWORD`, `MYSQL_DATABASE` |
| `mongo:*` | MongoDB | `MONGO_INITDB_ROOT_USERNAME`, `MONGO_INITDB_ROOT_PASSWORD` |
| `redis:*` / `valkey:*` | Redis | `REDIS_PASSWORD` (from command args or env) |
| `elasticsearch:*` / `opensearchproject/opensearch:*` | Elasticsearch | `ELASTIC_PASSWORD`, `xpack.security.enabled` |
| `rabbitmq:*` | RabbitMQ | `RABBITMQ_DEFAULT_USER`, `RABBITMQ_DEFAULT_PASS` |
| `minio/minio` | S3 (MinIO) | `MINIO_ROOT_USER`, `MINIO_ROOT_PASSWORD` |
| `memcached:*` | Memcached | None typically |
| `nats:*` | NATS | None typically |
| `confluentinc/cp-kafka:*` / `bitnami/kafka:*` | Kafka | Various |

---

## 6. Framework-Specific Parsers

### 6.1: Rails (config/database.yml)

```yaml
development:
  adapter: postgresql
  host: localhost
  port: 5432
  database: myapp_development
  username: postgres
  password: secret

production:
  adapter: postgresql
  url: <%= ENV['DATABASE_URL'] %>
```

**Mapping:**
- YAML top-level keys → environment names
- `adapter` → connection type
- Other keys → connection config fields
- ERB references (`<%= ENV['...'] %>`) → note as "requires ENV variable"

### 6.2: Django (settings.py)

```python
DATABASES = {
    'default': {
        'ENGINE': 'django.db.backends.postgresql',
        'HOST': 'localhost',
        'PORT': '5432',
        'NAME': 'myapp',
        'USER': 'postgres',
        'PASSWORD': 'secret',
    }
}

CACHES = {
    'default': {
        'BACKEND': 'django_redis.cache.RedisCache',
        'LOCATION': 'redis://localhost:6379/0',
    }
}
```

**Detection:**
- Parse `DATABASES` dict → database connections
- Parse `CACHES` dict → cache connections
- `ENGINE` field → connection type
- Handle `os.environ.get()` references

### 6.3: Spring Boot (application.yml / application.properties)

```yaml
spring:
  datasource:
    url: jdbc:postgresql://localhost:5432/myapp
    username: postgres
    password: secret
  redis:
    host: localhost
    port: 6379
  data:
    mongodb:
      uri: mongodb://localhost:27017/myapp
```

**Detection:**
- Parse JDBC URLs → strip `jdbc:` prefix, detect connection type
- Parse `spring.redis.*` → Redis connection
- Parse `spring.data.mongodb.*` → MongoDB connection

### 6.4: .NET (appsettings.json)

```json
{
  "ConnectionStrings": {
    "DefaultConnection": "Host=localhost;Port=5432;Database=myapp;Username=postgres;Password=secret",
    "Redis": "localhost:6379"
  }
}
```

**Detection:**
- Parse `ConnectionStrings` section
- Detect connection type from connection string format
- ADO.NET-style strings → parse key=value pairs

### 6.5: Cloudflare Workers (wrangler.toml)

```toml
[vars]
DATABASE_URL = "postgres://..."

[[d1_databases]]
binding = "DB"
database_name = "my-db"
database_id = "xxx"

[[r2_buckets]]
binding = "BUCKET"
bucket_name = "my-bucket"

[env.staging]
[env.staging.vars]
DATABASE_URL = "postgres://staging..."

[env.production]
[env.production.vars]
DATABASE_URL = "postgres://prod..."
```

**Detection:**
- Parse `[vars]` → default environment
- Parse `[env.*]` sections → named environments
- Parse `[[d1_databases]]` → Cloudflare D1 (SQLite)
- Parse `[[r2_buckets]]` → Cloudflare R2 (S3-compatible)

---

## 7. Confidence Scoring

Each detected connection receives a confidence score:

| Score | Label | Criteria |
|-------|-------|---------|
| 90-100 | **High** | Full URI detected, or all required fields present |
| 70-89 | **Medium** | Most fields present, some inferred or defaulted |
| 50-69 | **Low** | Key name matched but value unclear, or incomplete fields |
| < 50 | **Very Low** | Heuristic match, likely needs manual correction |

**Score factors:**
- URI detected: +40
- Host present: +20
- Port present: +10
- Database/bucket name present: +10
- Username present: +10
- Password present: +10
- Cloud service URL pattern matched: +15
- Key name matched expected pattern: +10
- Value format matches expected format: +10

**Presentation:**
- High confidence: shown as ready to import (pre-checked).
- Medium confidence: shown as ready to import (pre-checked) with "verify" hint.
- Low confidence: shown unchecked, user must explicitly include.
- Very Low: shown unchecked with warning icon, likely needs editing.

---

## 8. Deduplication

When multiple sources detect the same connection:

```
Priority order:
  1. .env file (most explicit, user-defined)
  2. Docker Compose (local development standard)
  3. Framework config files (may contain placeholders)

Deduplication rules:
  - Same host + port + database → same connection
  - Same URI → same connection
  - If duplicate found, keep higher-priority source
  - Merge credentials from both sources if one is incomplete
```

---

## 9. Error Handling

| Error | Handling |
|-------|---------|
| File not readable (permissions) | Skip file, log warning, show in results as "skipped" |
| Malformed .env file | Parse what's possible, skip malformed lines, show warnings |
| Invalid YAML | Skip file, show error in results |
| Binary file encountered | Skip silently |
| Circular symlinks | Detect and skip |
| Very large file (> 1 MB) | Skip with warning "File too large for auto-detection" |
| Encrypted .env file (.env.enc) | Skip with note "Encrypted file detected — manual import needed" |
