import { defineCollection } from "astro:content";
import { glob, file } from "astro/loaders";
import { z } from "astro/zod";

const projects = defineCollection({
  loader: glob({ base: "./src/content/projects", pattern: "**/*.md" }),
  schema: z.object({
    title: z.string(),
    role: z.string(),
    period: z.string(),
    impact: z.array(z.string()),
    demoUrl: z.url().optional(),
    repoUrl: z.url(),
    featured: z.boolean(),
  }),
});

export const collections = { projects };
