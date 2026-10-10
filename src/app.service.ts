import { Injectable } from "@nestjs/common";

@Injectable()
export class AppService {
  health() {
    return {
      status: "ok",
      service: "malang-tani-backend",
      time: new Date().toISOString(),
    };
  }
}
