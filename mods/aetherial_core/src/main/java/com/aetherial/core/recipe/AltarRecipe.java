package com.aetherial.core.recipe;

import com.aetherial.core.registry.ModRegistries;
import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import net.minecraft.core.NonNullList;
import net.minecraft.core.RegistryAccess;
import net.minecraft.network.FriendlyByteBuf;
import net.minecraft.resources.ResourceLocation;
import net.minecraft.util.GsonHelper;
import net.minecraft.world.Container;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.crafting.Ingredient;
import net.minecraft.world.item.crafting.Recipe;
import net.minecraft.world.item.crafting.RecipeSerializer;
import net.minecraft.world.item.crafting.RecipeType;
import net.minecraft.world.item.crafting.ShapedRecipe;
import net.minecraft.world.level.Level;
import org.jetbrains.annotations.Nullable;

import java.util.ArrayList;
import java.util.List;

public class AltarRecipe implements Recipe<Container> {
    private final ResourceLocation id;
    private final Ingredient core;
    private final NonNullList<Ingredient> outerIngredients;
    private final ItemStack result;
    private final int energy;
    private final int craftTime;
    private final int tier;

    public AltarRecipe(ResourceLocation id, Ingredient core, NonNullList<Ingredient> outerIngredients,
                       ItemStack result, int energy, int craftTime, int tier) {
        this.id = id;
        this.core = core;
        this.outerIngredients = outerIngredients;
        this.result = result;
        this.energy = energy;
        this.craftTime = craftTime;
        this.tier = tier;
    }

    @Override
    public boolean matches(Container inv, Level level) {
        if (!core.test(inv.getItem(0))) {
            return false;
        }
        List<ItemStack> present = new ArrayList<>();
        for (int i = 1; i <= 4; i++) {
            ItemStack s = inv.getItem(i);
            if (!s.isEmpty()) {
                present.add(s);
            }
        }
        if (present.size() != outerIngredients.size()) {
            return false;
        }
        boolean[] used = new boolean[present.size()];
        for (Ingredient req : outerIngredients) {
            boolean matched = false;
            for (int j = 0; j < present.size(); j++) {
                if (!used[j] && req.test(present.get(j))) {
                    used[j] = true;
                    matched = true;
                    break;
                }
            }
            if (!matched) {
                return false;
            }
        }
        return true;
    }

    @Override
    public ItemStack assemble(Container inv, RegistryAccess access) {
        return result.copy();
    }

    @Override
    public boolean canCraftInDimensions(int width, int height) {
        return true;
    }

    @Override
    public ItemStack getResultItem(RegistryAccess access) {
        return result;
    }

    public ItemStack getResultPreview() {
        return result;
    }

    public Ingredient getCore() {
        return core;
    }

    public NonNullList<Ingredient> getOuterIngredients() {
        return outerIngredients;
    }

    public int getEnergy() {
        return energy;
    }

    public int getCraftTime() {
        return craftTime;
    }

    public int getTier() {
        return tier;
    }

    @Override
    public ResourceLocation getId() {
        return id;
    }

    @Override
    public RecipeSerializer<?> getSerializer() {
        return ModRegistries.ALTAR_RECIPE_SERIALIZER.get();
    }

    @Override
    public RecipeType<?> getType() {
        return ModRegistries.ALTAR_RECIPE_TYPE.get();
    }

    public static class Serializer implements RecipeSerializer<AltarRecipe> {
        @Override
        public AltarRecipe fromJson(ResourceLocation id, JsonObject json) {
            Ingredient core = Ingredient.fromJson(GsonHelper.getAsJsonObject(json, "core"));
            JsonArray arr = GsonHelper.getAsJsonArray(json, "ingredients");
            NonNullList<Ingredient> list = NonNullList.create();
            for (int i = 0; i < arr.size() && i < 4; i++) {
                list.add(Ingredient.fromJson(arr.get(i)));
            }
            ItemStack result = ShapedRecipe.itemStackFromJson(GsonHelper.getAsJsonObject(json, "result"));
            int energy = GsonHelper.getAsInt(json, "energy", 4000);
            int craftTime = GsonHelper.getAsInt(json, "craft_time", 80);
            int tier = GsonHelper.getAsInt(json, "tier", 2);
            return new AltarRecipe(id, core, list, result, energy, craftTime, tier);
        }

        @Override
        public @Nullable AltarRecipe fromNetwork(ResourceLocation id, FriendlyByteBuf buf) {
            Ingredient core = Ingredient.fromNetwork(buf);
            int size = buf.readVarInt();
            NonNullList<Ingredient> list = NonNullList.withSize(size, Ingredient.EMPTY);
            for (int i = 0; i < size; i++) {
                list.set(i, Ingredient.fromNetwork(buf));
            }
            ItemStack result = buf.readItem();
            int energy = buf.readVarInt();
            int craftTime = buf.readVarInt();
            int tier = buf.readVarInt();
            return new AltarRecipe(id, core, list, result, energy, craftTime, tier);
        }

        @Override
        public void toNetwork(FriendlyByteBuf buf, AltarRecipe recipe) {
            recipe.core.toNetwork(buf);
            buf.writeVarInt(recipe.outerIngredients.size());
            for (Ingredient ing : recipe.outerIngredients) {
                ing.toNetwork(buf);
            }
            buf.writeItem(recipe.result);
            buf.writeVarInt(recipe.energy);
            buf.writeVarInt(recipe.craftTime);
            buf.writeVarInt(recipe.tier);
        }
    }
}
