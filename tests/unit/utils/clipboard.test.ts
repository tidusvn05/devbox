import { describe, it, expect } from "vitest";
import {
  detectPasteContent,
  PasteContentType,
} from "~/utils/clipboard";

describe("detectPasteContent", () => {
  describe("URI detection", () => {
    it("detects postgres URI", () => {
      const result = detectPasteContent(
        "postgres://user:pass@localhost:5432/mydb"
      );
      expect(result.type).toBe(PasteContentType.ConnectionUri);
      expect(result.connectionType).toBe("postgres");
    });

    it("detects postgresql URI with scheme alias", () => {
      const result = detectPasteContent(
        "postgresql://localhost/mydb"
      );
      expect(result.type).toBe(PasteContentType.ConnectionUri);
      expect(result.connectionType).toBe("postgres");
    });

    it("detects mysql URI", () => {
      const result = detectPasteContent("mysql://root:pass@localhost:3306/db");
      expect(result.type).toBe(PasteContentType.ConnectionUri);
      expect(result.connectionType).toBe("mysql");
    });

    it("detects mongodb URI", () => {
      const result = detectPasteContent(
        "mongodb://user:pass@localhost:27017/mydb"
      );
      expect(result.type).toBe(PasteContentType.ConnectionUri);
      expect(result.connectionType).toBe("mongodb");
    });

    it("detects redis URI", () => {
      const result = detectPasteContent("redis://:password@localhost:6379/0");
      expect(result.type).toBe(PasteContentType.ConnectionUri);
      expect(result.connectionType).toBe("redis");
    });

    it("detects amqp URI", () => {
      const result = detectPasteContent(
        "amqp://guest:guest@localhost:5672/vhost"
      );
      expect(result.type).toBe(PasteContentType.ConnectionUri);
      expect(result.connectionType).toBe("amqp");
    });
  });

  describe(".env content detection", () => {
    it("detects multi-line .env content", () => {
      const content =
        "DATABASE_URL=postgres://localhost/mydb\nREDIS_URL=redis://localhost:6379\n";
      const result = detectPasteContent(content);
      expect(result.type).toBe(PasteContentType.EnvContent);
    });

    it("detects single .env line", () => {
      const result = detectPasteContent("DATABASE_URL=postgres://localhost/mydb");
      // Single line KEY=VALUE that looks like env
      expect([PasteContentType.EnvContent, PasteContentType.ConnectionUri]).toContain(
        result.type
      );
    });
  });

  describe("JSON detection", () => {
    it("detects JSON object with connection data", () => {
      const json = JSON.stringify({
        host: "localhost",
        port: 5432,
        database: "mydb",
        username: "postgres",
      });
      const result = detectPasteContent(json);
      expect(result.type).toBe(PasteContentType.JsonConfig);
    });

    it("detects JSON array of connections", () => {
      const json = JSON.stringify([
        { name: "DB1", connection_type: "postgres", config: {} },
        { name: "DB2", connection_type: "redis", config: {} },
      ]);
      const result = detectPasteContent(json);
      expect(result.type).toBe(PasteContentType.JsonConfig);
    });
  });

  describe("unknown content", () => {
    it("returns unknown for plain text", () => {
      const result = detectPasteContent("Hello, World!");
      expect(result.type).toBe(PasteContentType.Unknown);
    });

    it("returns unknown for empty string", () => {
      const result = detectPasteContent("");
      expect(result.type).toBe(PasteContentType.Unknown);
    });
  });
});
