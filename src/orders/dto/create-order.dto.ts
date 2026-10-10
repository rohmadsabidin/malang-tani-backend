import {
  IsString,
  IsIn,
  IsInt,
  Min,
  MaxLength,
  MinLength,
  ValidateNested,
  ArrayMinSize,
} from "class-validator";
import { Type } from "class-transformer";

export class OrderItemDto {
  @IsInt()
  @Min(1)
  productId: number;

  @IsInt()
  @Min(1)
  qty: number;
}

export class CreateOrderDto {
  @IsString()
  @MinLength(2)
  @MaxLength(100)
  customerName: string;

  @IsString()
  @MinLength(6)
  @MaxLength(30)
  phone: string;

  @IsString()
  @MinLength(10)
  address: string;

  @Type(() => OrderItemDto)
  @ValidateNested({ each: true })
  @ArrayMinSize(1)
  items: OrderItemDto[];
}

export class UpdateOrderStatusDto {
  @IsIn(["MENUNGGU", "DIPROSES", "SELESAI", "BATAL"])
  status: "MENUNGGU" | "DIPROSES" | "SELESAI" | "BATAL";
}
