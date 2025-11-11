## minimum docker image axum web server

## aarch64

```bash
docker build --platform=linux/arm64 --no-cache -f Dockerfile -t my-axum .
docker run --rm -p 8080:8080 localhost/my-axum:latest
```

## x86_64

```bash
docker build -f Dockerfile.x86_64 -t my-axum-x86_64 .
docker run --rm --platform linux/amd64 -p 8080:8080 localhost/my-axum-x86_64:latest
```

