import { Module } from "@nestjs/common";
import { TypeOrmModule } from "@nestjs/typeorm";
import { join } from "path";
import { AppService } from "./app.service";
import { HealthController } from "./health/health.controller";
import { UsersModule } from "./users/users.module";
import { AuthModule } from "./auth/auth.module";
import { CategoriesModule } from "./categories/categories.module";
import { ProductsModule } from "./products/products.module";
import { OrdersModule } from "./orders/orders.module";
import { SeedModule } from "./seed/seed.module";
import { User } from "./users/user.entity";
import { Category } from "./categories/category.entity";
import { Product } from "./products/product.entity";
import { Order } from "./orders/order.entity";
import { OrderItem } from "./orders/order-item.entity";

@Module({
  imports: [
    TypeOrmModule.forRoot({
      type: "better-sqlite3",
      database: join(process.cwd(), "malang-tani.sqlite"),
      entities: [User, Category, Product, Order, OrderItem],
      synchronize: true,
    }),
    UsersModule,
    AuthModule,
    CategoriesModule,
    ProductsModule,
    OrdersModule,
    SeedModule,
  ],
  controllers: [HealthController],
  providers: [AppService],
})
export class AppModule {}
