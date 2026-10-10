import {
  Injectable,
  NotFoundException,
  ConflictException,
  BadRequestException,
} from "@nestjs/common";
import { InjectRepository } from "@nestjs/typeorm";
import { Repository, In, Like, } from "typeorm";
import { Product } from "./product.entity";
import { CreateProductDto } from "./dto/create-product.dto";
import { UpdateProductDto } from "./dto/update-product.dto";
import { CategoriesService } from "../categories/categories.service";
import { slugify } from "../common/slugify";

@Injectable()
export class ProductsService {
  constructor(
    @InjectRepository(Product)
    private readonly productsRepository: Repository<Product>,
    private readonly categoriesService: CategoriesService,
  ) {}

  async findAll(options?: {
    search?: string;
    category?: string;
  }): Promise<Product[]> {
    const where: Record<string, unknown> = {};
    if (options?.category) {
      const category = await this.categoriesService
        .findAll()
        .then((list) => list.find((c) => c.slug === options.category));
      if (!category) return [];
      where.categoryId = category.id;
    }
    if (options?.search) {
      where.name = Like(`%${options.search}%`);
    }
    return this.productsRepository.find({
      where,
      relations: { category: true },
      order: { id: "ASC" },
    });
  }

  async findOne(id: number): Promise<Product> {
    const product = await this.productsRepository.findOne({
      where: { id },
      relations: { category: true },
    });
    if (!product) {
      throw new NotFoundException(`Produk #${id} tidak ditemukan.`);
    }
    return product;
  }

  async findBySlug(slug: string): Promise<Product> {
    const product = await this.productsRepository.findOne({
      where: { slug },
      relations: { category: true },
    });
    if (!product) {
      throw new NotFoundException(`Produk "${slug}" tidak ditemukan.`);
    }
    return product;
  }

  findByIds(ids: number[]): Promise<Product[]> {
    return this.productsRepository.find({ where: { id: In(ids) } });
  }

  async create(dto: CreateProductDto): Promise<Product> {
    await this.categoriesService.findOne(dto.categoryId);

    const slug = slugify(dto.slug || dto.name);
    await this.assertSlugAvailable(slug);

    const product = this.productsRepository.create({
      name: dto.name,
      slug,
      description: dto.description,
      price: dto.price,
      stock: dto.stock,
      emoji: dto.emoji || "🌾",
      categoryId: dto.categoryId,
    });
    const saved = await this.productsRepository.save(product);
    return this.findOne(saved.id);
  }

  async update(id: number, dto: UpdateProductDto): Promise<Product> {
    const product = await this.findOne(id);

    if (dto.categoryId) {
      await this.categoriesService.findOne(dto.categoryId);
    }

    if (dto.slug || dto.name) {
      const slug = slugify(dto.slug || product.name);
      if (slug !== product.slug) {
        await this.assertSlugAvailable(slug, id);
        product.slug = slug;
      }
    }

    Object.assign(product, {
      ...(dto.name !== undefined && { name: dto.name }),
      ...(dto.description !== undefined && { description: dto.description }),
      ...(dto.price !== undefined && { price: dto.price }),
      ...(dto.stock !== undefined && { stock: dto.stock }),
      ...(dto.emoji !== undefined && { emoji: dto.emoji }),
      ...(dto.categoryId !== undefined && { categoryId: dto.categoryId }),
    });

    await this.productsRepository.save(product);
    return this.findOne(id);
  }

  async remove(id: number): Promise<void> {
    const product = await this.findOne(id);
    await this.productsRepository.remove(product);
  }

  private async assertSlugAvailable(slug: string, exceptId?: number) {
    const existing = await this.productsRepository.findOne({
      where: { slug },
    });
    if (existing && existing.id !== exceptId) {
      throw new ConflictException(`Slug "${slug}" sudah dipakai produk lain.`);
    }
    if (!slug) {
      throw new BadRequestException("Slug tidak boleh kosong.");
    }
  }
}
