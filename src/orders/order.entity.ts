import {
  Entity,
  PrimaryGeneratedColumn,
  Column,
  CreateDateColumn,
  UpdateDateColumn,
  OneToMany,
  Relation,
} from "typeorm";
import { OrderItem } from "./order-item.entity";

export type OrderStatus = "MENUNGGU" | "DIPROSES" | "SELESAI" | "BATAL";

@Entity("orders")
export class Order {
  @PrimaryGeneratedColumn()
  id: number;

  @Column()
  customerName: string;

  @Column()
  phone: string;

  @Column({ type: "text" })
  address: string;

  @Column({ type: "integer" })
  total: number;

  @Column({ type: "simple-enum", enum: ["MENUNGGU", "DIPROSES", "SELESAI", "BATAL"], default: "MENUNGGU" })
  status: OrderStatus;

  @OneToMany(() => OrderItem, (item) => item.order, { cascade: true })
  items: Relation<OrderItem>[];

  @CreateDateColumn()
  createdAt: Date;

  @UpdateDateColumn()
  updatedAt: Date;
}
