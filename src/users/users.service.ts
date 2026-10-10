import { Injectable } from "@nestjs/common";
import { InjectRepository } from "@nestjs/typeorm";
import { Repository } from "typeorm";
import * as bcrypt from "bcryptjs";
import { User } from "./user.entity";

@Injectable()
export class UsersService {
  constructor(
    @InjectRepository(User)
    private readonly usersRepository: Repository<User>,
  ) {}

  findByUsername(username: string): Promise<User | null> {
    return this.usersRepository.findOne({ where: { username } });
  }

  async create(
    username: string,
    password: string,
    name: string,
    role = "admin",
  ): Promise<User> {
    const user = this.usersRepository.create({
      username,
      passwordHash: await bcrypt.hash(password, 10),
      name,
      role,
    });
    return this.usersRepository.save(user);
  }
}
