import { ValidationPipe } from "@nestjs/common";
import { INestApplication } from "@nestjs/common";

export function configureApp(app: INestApplication): void {
  const origins = (
    process.env.CORS_ORIGINS ??
    "http://localhost:3000,http://localhost:3001"
  )
    .split(",")
    .map((origin) => origin.trim())
    .filter(Boolean);

  app.enableCors({
    origin: origins,
    credentials: true,
  });

  app.useGlobalPipes(
    new ValidationPipe({
      whitelist: true,
      transform: true,
      forbidNonWhitelisted: true,
      transformOptions: { enableImplicitConversion: true },
    }),
  );
}
