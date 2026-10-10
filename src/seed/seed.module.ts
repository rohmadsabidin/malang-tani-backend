import { Module } from "@nestjs/common";
import { TypeOrmModule } from "@nestjs/typeorm";
import { User } from "../users/user.entity";
import { Category } from "../categories/category.entity";
import { Product } from "../products/product.entity";
import { UsersModule } from "../users/users.module";
import { SeedService } from "./seed.service";

@Module({
  imports: [TypeOrmModule.forFeature([User, Category, Product]), UsersModule],
  providers: [SeedService],
})
export class SeedModule {}
