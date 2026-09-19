# Docker local y Google Cloud Run

## Requisitos

Docker y Compose v2, `Cargo.lock` y `keys/public.pem`.
`docker/common` contiene una copia de la dependencia local `../common` para que
Cloud Build pueda construir usando solo este repositorio. Si cambia `../common`,
actualiza esa copia antes de publicar.
Las macros SQLx usan la metadata versionada en `.sqlx` durante la compilación.
Tras cambiar el esquema o las consultas, actualízala con `cargo sqlx prepare`
contra una BD con el esquema vigente.

## Local

Configura `.env` tomando `.env.example` como referencia. Dentro de Docker,
`localhost` apunta al contenedor: para PostgreSQL en el host de Docker Desktop usa
`host.docker.internal` como host en `DATABASE_URL`.

```sh
docker compose up --build -d
docker image inspect formservice-ca:local --format '{{.Os}}/{{.Architecture}}'
curl -i http://localhost:8081/forms
docker compose down
```

Sin `platform` explícito Docker utiliza la arquitectura nativa del daemon.
`GET /forms` no es una ruta registrada: un 404 confirma conectividad HTTP.
`POST /forms` sin JWT debe devolver 401.
La clave pública se monta en modo lectura; `.env` y las claves no se copian.
El proceso usa un usuario sin privilegios.

Para probar otra ruta de clave o el puerto inyectado por Cloud Run:

```sh
docker run --rm --env-file .env -e PORT=8080 \
  -e JWT_PUBLIC_PEM_PATH=/app/public.pem -p 8081:8080 \
  -v "$PWD/keys/public.pem:/app/public.pem:ro" formservice-ca:local
```

## TLS PostgreSQL

`Cargo.toml` ya activa `runtime-tokio-rustls` en SQLx 0.8.
SQLx acepta `sslmode` en `DATABASE_URL`. El valor predeterminado `prefer`
permite conexión sin TLS si el servidor no lo soporta.
Para exigir validación de certificado y nombre del servidor usa:

```text
postgres://USER:PASSWORD@DB_HOST:5432/DATABASE?sslmode=verify-full&sslrootcert=/app/certs/server-ca.pem
```

Monta la CA en esa ruta en ejecución. `sslmode=require` exige cifrado; para
validar identidad utiliza `verify-full`. La imagen incluye certificados CA del
sistema. No modifica la configuración TLS del servidor PostgreSQL.

## Google Cloud Run

Cloud Run necesita `linux/amd64`, incluso cuando el equipo local es ARM64.
La aplicación escucha en `0.0.0.0:$PORT`; la imagen usa 8080 por defecto y
Compose publica el servicio local en 8081. Cloud Run termina
el TLS HTTP. Sustituye los valores siguientes por recursos existentes.
La BD debe ser accesible desde Cloud Run en ejecución.

```sh
export IMAGE=REGION-docker.pkg.dev/PROJECT/REPOSITORY/formservice-ca:VERSION
docker buildx build --platform linux/amd64 \
  -t "$IMAGE" --push .

gcloud run deploy formservice-ca --image "$IMAGE" --region REGION \
  --port 8080 \
  --set-env-vars JWT_PUBLIC_PEM_PATH=/app/keys/public.pem \
  --set-secrets DATABASE_URL=DATABASE_URL_SECRET:latest,/app/keys/public.pem=JWT_PUBLIC_PEM_SECRET:latest
```

La cuenta de servicio necesita acceso a los secretos. Si PostgreSQL requiere una
CA privada, monta también su secreto y referencia su ruta con `sslrootcert`.
Configura la conectividad VPC cuando la BD use una IP privada.
