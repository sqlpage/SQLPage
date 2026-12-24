FROM python:3.12-slim
RUN pip install --no-cache-dir --only-binary=:all: "psycopg[binary]==3.3.11"
WORKDIR /app
COPY worker.py .
USER nobody
CMD ["python", "-B", "worker.py"]
