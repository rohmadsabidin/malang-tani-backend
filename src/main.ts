import "reflect-metadata";
import { NestFactory } from "@nestjs/core";
import { Logger } from "@nestjs/common";
import { AppModule } from "./app.module";
import { configureApp } from "./bootstrap";

async function bootstrap() {
  const app = await NestFactory.create(AppModule);
  configureApp(app);
  const logger = new Logger("Bootstrap");

  const port = Number(process.env.PORT) || 4000;
  await app.listen(port, "0.0.0.0");
  logger.log(`API Malang Tani berjalan di http://localhost:${port}`);
}

bootstrap();
