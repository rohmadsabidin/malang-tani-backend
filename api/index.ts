import "reflect-metadata";
import { NestFactory } from "@nestjs/core";
import { AppModule } from "../src/app.module";
import { configureApp } from "../src/bootstrap";

let server: any;

async function bootstrap(): Promise<any> {
  const app = await NestFactory.create(AppModule, {
    logger: process.env.VERCEL_ENV === "production" ? ["error", "warn"] : ["error", "warn", "log"],
  });
  configureApp(app);
  await app.init();
  return app.getHttpAdapter().getInstance();
}

export default async function handler(req: any, res: any): Promise<void> {
  if (!server) {
    server = await bootstrap();
  }
  server(req, res);
}
