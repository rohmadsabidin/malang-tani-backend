import { Injectable, Logger, OnModuleInit } from "@nestjs/common";
import { InjectRepository } from "@nestjs/typeorm";
import { Repository } from "typeorm";
import { User } from "../users/user.entity";
import { Category } from "../categories/category.entity";
import { Product } from "../products/product.entity";
import { UsersService } from "../users/users.service";
import { slugify } from "../common/slugify";

const CATEGORY_SEED = [
  { name: "Benih", slug: "benih", description: "Benih sayur & tanaman unggul" },
  { name: "Pupuk", slug: "pupuk", description: "Pupuk organik & anorganik" },
  {
    name: "Alat Pertanian",
    slug: "alat-pertanian",
    description: "Cangkul, sabit, sprayer, dll.",
  },
  {
    name: "Pestisida",
    slug: "pestisida",
    description: "Pestisida & obat tanaman aman",
  },
];

const PRODUCT_SEED: Array<{
  name: string;
  category: string;
  price: number;
  stock: number;
  emoji: string;
  description: string;
}> = [
  {
    name: "Benih Cabai Merah Keriting",
    category: "Benih",
    price: 45000,
    stock: 120,
    emoji: "🌶️",
    description:
      "Benih cabai merah keriting hibrida, daya kecambah > 90%. Cocok untuk dataran tinggi Malang.",
  },
  {
    name: "Benih Tomat Apel F1",
    category: "Benih",
    price: 52000,
    stock: 80,
    emoji: "🍅",
    description:
      "Varietas tomat apel dengan buah padat dan tahan penyakit. Panen umur 70 hari.",
  },
  {
    name: "Benih Sawi Hijau",
    category: "Benih",
    price: 12000,
    stock: 200,
    emoji: "🥬",
    description:
      "Benih sawi hijau, tumbuh cepat, siap panen 25–30 hari setelah tanam.",
  },
  {
    name: "Pupuk Kandang Kambing Matang",
    category: "Pupuk",
    price: 35000,
    stock: 60,
    emoji: "🐑",
    description:
      "Pupuk organik kambing yang sudah matang sempurna, karung 25 kg. Aman untuk semua tanaman.",
  },
  {
    name: "Pupuk NPK Mutiara 16-16-16",
    category: "Pupuk",
    price: 28000,
    stock: 150,
    emoji: "🧪",
    description:
      "Pupuk majemuk NPK kemasan 1 kg untuk mempercepat pertumbuhan vegetatif tanaman.",
  },
  {
    name: "Pupuk Organik Cair (POC) Malang Tani",
    category: "Pupuk",
    price: 30000,
    stock: 90,
    emoji: "🧴",
    description:
      "POC hasil fermentasi, memperbaiki struktur tanah dan meningkatkan hasil panen. Botol 1 liter.",
  },
  {
    name: "Cangkul Baja Malang",
    category: "Alat Pertanian",
    price: 85000,
    stock: 40,
    emoji: "⛏️",
    description:
      "Cangkul baja tempa, kuat dan awet. Cocok untuk pengolahan tanah sawah maupun kebun.",
  },
  {
    name: "Sprayer Manual 16 Liter",
    category: "Alat Pertanian",
    price: 185000,
    stock: 25,
    emoji: "🚿",
    description:
      "Sprayer manual kapasitas 16 liter dengan tekanan stabil untuk penyemprotan pupuk & pestisida.",
  },
  {
    name: "Sabit Baja Nanas",
    category: "Alat Pertanian",
    price: 45000,
    stock: 70,
    emoji: "🔪",
    description:
      "Sabit baja nanas untuk memanen dan membersihkan lahan. Sudut mata pisau presisi.",
  },
  {
    name: "Pestisida Nabati Neem Oil",
    category: "Pestisida",
    price: 38000,
    stock: 85,
    emoji: "🍃",
    description:
      "Minyak nimbi (neem oil) untuk mengendalikan hama penghisap secara alami. Botol 500 ml.",
  },
  {
    name: "Fungisida Sistemik",
    category: "Pestisida",
    price: 55000,
    stock: 55,
    emoji: "🛡️",
    description:
      "Fungisida sistemik untuk mengatasi jamur pada cabai, tomat, dan sayuran daun. Kemasan 100 gram.",
  },
  {
    name: "Trichoderma Biopestisida",
    category: "Pestisida",
    price: 25000,
    stock: 4,
    emoji: "🦠",
    description:
      "Agens hayati Trichoderma untuk menekan penyakit layu fusarium pada tanah. Kemasan 200 gram.",
  },
];

@Injectable()
export class SeedService implements OnModuleInit {
  private readonly logger = new Logger("SeedService");

  constructor(
    @InjectRepository(User)
    private readonly usersRepository: Repository<User>,
    @InjectRepository(Category)
    private readonly categoriesRepository: Repository<Category>,
    @InjectRepository(Product)
    private readonly productsRepository: Repository<Product>,
    private readonly usersService: UsersService,
  ) {}

  async onModuleInit(): Promise<void> {
    await this.seedAdmin();
    await this.seedCatalog();
  }

  private async seedAdmin(): Promise<void> {
    const count = await this.usersRepository.count();
    if (count > 0) return;

    await this.usersService.create("admin", "admin123", "Admin Malang Tani");
    this.logger.log("Akun admin dibuat (username: admin, password: admin123)");
  }

  private async seedCatalog(): Promise<void> {
    const count = await this.productsRepository.count();
    if (count > 0) return;

    const categories = new Map<string, Category>();
    for (const item of CATEGORY_SEED) {
      const category = await this.categoriesRepository.findOne({
        where: { name: item.name },
      });
      categories.set(
        item.name,
        category ?? (await this.categoriesRepository.save(item)),
      );
    }

    for (const item of PRODUCT_SEED) {
      const category = categories.get(item.category);
      if (!category) continue;
      await this.productsRepository.save({
        name: item.name,
        slug: slugify(item.name),
        description: item.description,
        price: item.price,
        stock: item.stock,
        emoji: item.emoji,
        categoryId: category.id,
      });
    }

    this.logger.log(`Seed selesai: ${PRODUCT_SEED.length} produk dimuat.`);
  }
}
