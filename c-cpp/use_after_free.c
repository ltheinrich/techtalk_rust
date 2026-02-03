#include <stdlib.h>
#include <stdio.h>

int *create_array(int len, int mul)
{
    int *arr = malloc(len * sizeof(int));
    for (int i = 0; i < len; i++)
    {
        arr[i] = mul * i;
    }
    free(arr);

    return arr;
}

int main()
{
    int *arr1 = create_array(100, 10);
    int *arr2 = create_array(100, 2);
    printf("%d\n", arr1[90]); // 180
}
