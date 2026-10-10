import {
  Injectable,
  NotFoundException,
  BadRequestException,
} from "@nestjs/common";
import { InjectRepository } from "@nestjs/typeorm";
import { Repository, In } from "typeorm";
import { Order, OrderStatus } from "./order.entity";
import { OrderItem } from "./order-item.entity";
import { CreateOrderDto, UpdateOrderStatusDto } from "./dto/create-order.dto";
import { ProductsService } from "../products/products.service";

@Injectable()
export class OrdersService {
  constructor(
    @InjectRepository(Order)
    private readonly ordersRepository: Repository<Order>,
    private readonly productsService: ProductsService,
  ) {}

  findAll(): Promise<Order[]> {
    return this.ordersRepository.find({
      relations: { items: { product: true } },
      order: { id: "DESC" },
    });
  }

  async findOne(id: number): Promise<Order> {
    const order = await this.ordersRepository.findOne({
      where: { id },
      relations: { items: { product: true } },
    });
    if (!order) {
      throw new NotFoundException(`Pesanan #${id} tidak ditemukan.`);
    }
    return order;
  }

  async create(dto: CreateOrderDto): Promise<Order> {
    const productIds = dto.items.map((item) => item.productId);
    const products = await this.productsService.findByIds(productIds);

    const foundIds = new Set(products.map((p) => p.id));
    const missing = productIds.filter((id) => !foundIds.has(id));
    if (missing.length > 0) {
      throw new BadRequestException(
        `Produk berikut tidak ditemukan: ${missing.join(", ")}.`,
      );
    }

    const items: OrderItem[] = dto.items.map((item) => {
      const product = products.find((p) => p.id === item.productId)!;
      if (product.stock < item.qty) {
        throw new BadRequestException(
          `Stok "${product.name}" tidak cukup (sisa ${product.stock}).`,
        );
      }
      const orderItem = new OrderItem();
      orderItem.productId = product.id;
      orderItem.qty = item.qty;
      orderItem.price = product.price;
      return orderItem;
    });

    const total = items.reduce((sum, item) => sum + item.price * item.qty, 0);

    const order = this.ordersRepository.create({
      customerName: dto.customerName,
      phone: dto.phone,
      address: dto.address,
      total,
      status: "MENUNGGU",
      items,
    });

    // Kurangi stok produk
    for (const item of items) {
      const product = products.find((p) => p.id === item.productId)!;
      product.stock -= item.qty;
      await this.productsService.update(product.id, { stock: product.stock });
    }

    const saved = await this.ordersRepository.save(order);
    return this.findOne(saved.id);
  }

  async updateStatus(id: number, dto: UpdateOrderStatusDto): Promise<Order> {
    const order = await this.findOne(id);
    order.status = dto.status as OrderStatus;
    await this.ordersRepository.save(order);
    return this.findOne(id);
  }
}
